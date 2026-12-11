//! EX1 request/state boundary only. No execution, I/O, worker or subscriptions.
use super::*;

pub const MAX_CALCULATION_RESULT_BYTES: usize = 1_024;

/// Host-owned identity, supplied only after source authorization/module preflight.
/// Generation advances on committed document replacement, never on a failed load.
/// Grant/snapshot IDs must not be reused for different grants or module bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalculationAuthority {
    pub document_generation: u64,
    pub grant_id: u64,
    pub module_snapshot_id: u64,
    pub module: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalculationIdentity {
    pub authority: CalculationAuthority,
    pub request_id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalculationRequest {
    pub identity: CalculationIdentity,
    pub inputs: [u32; 2],
}

pub(super) struct PendingCalculation {
    request: CalculationRequest,
    expressions: [Expr; 2],
    pub output: String,
    pub output_changed: bool,
    dispatched: bool,
}

impl Engine {
    fn calculation_inputs(&self, expressions: &[Expr; 2]) -> Result<[u32; 2], Error> {
        let mut inputs = [0; 2];
        for (index, expression) in expressions.iter().enumerate() {
            inputs[index] = self
                .evaluate_value(expression, None)
                .0
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(|| {
                    Error(format!(
                        "ex1calculate.inputs[{index}]: expected a u32 integer"
                    ))
                })?;
        }
        Ok(inputs)
    }

    pub(super) fn request_calculation(
        &mut self,
        module: String,
        expressions: [Expr; 2],
        output: String,
    ) -> Result<(), Error> {
        let authority = self
            .calculation_authority
            .as_ref()
            .filter(|authority| authority.module == module)
            .ok_or_else(|| Error("ex1calculate: no host authorization".into()))?
            .clone();
        if self.pending_calculation.is_some() {
            return Err(Error("ex1calculate: calculation is busy".into()));
        }
        let inputs = self.calculation_inputs(&expressions)?;
        let request_id = self
            .next_calculation_id
            .checked_add(1)
            .ok_or_else(|| Error("ex1calculate: request identity exhausted".into()))?;
        self.next_calculation_id = request_id;
        self.pending_calculation = Some(PendingCalculation {
            request: CalculationRequest {
                identity: CalculationIdentity {
                    authority,
                    request_id,
                },
                inputs,
            },
            expressions,
            output,
            output_changed: false,
            dispatched: false,
        });
        Ok(())
    }

    /// Consume the outbound request once while retaining its state/conflict guard.
    pub fn take_calculation_request(&mut self) -> Option<CalculationRequest> {
        let pending = self.pending_calculation.as_mut()?;
        if pending.dispatched {
            return None;
        }
        pending.dispatched = true;
        Some(pending.request.clone())
    }

    /// Invalidate engine results. A host worker must separately retain its busy
    /// capacity until execution ends, even after cancellation/revocation.
    pub fn cancel_calculation(&mut self) {
        self.pending_calculation = None;
    }

    pub fn revoke_calculation_authority(&mut self) {
        self.cancel_calculation();
        self.calculation_authority = None;
    }

    /// Called on the state-owning thread. A mismatched completion cannot consume
    /// a newer request; a matching completion is consumed even on error/discard.
    pub fn complete_calculation(
        &mut self,
        identity: &CalculationIdentity,
        result: Result<String, String>,
    ) -> Result<MutationResult, Error> {
        let pending = self
            .pending_calculation
            .as_ref()
            .filter(|pending| pending.dispatched && &pending.request.identity == identity)
            .ok_or_else(|| Error("ex1calculate: stale or unknown completion".into()))?;
        if self.calculation_authority.as_ref() != Some(&identity.authority) {
            return Err(Error("ex1calculate: authority no longer matches".into()));
        }
        let inputs = self.calculation_inputs(&pending.expressions);
        let pending = self
            .pending_calculation
            .take()
            .expect("matched pending request");
        if pending.output_changed || inputs? != pending.request.inputs {
            return Err(Error(
                "ex1calculate: input or output conflict; result discarded".into(),
            ));
        }
        let output =
            result.map_err(|_| Error("ex1calculate: guest failed; output preserved".into()))?;
        if output.len() > MAX_CALCULATION_RESULT_BYTES {
            return Err(Error(
                "ex1calculate: result exceeds 1024 UTF-8 bytes".into(),
            ));
        }
        self.write_state(&pending.output, Value::String(output))
    }
}
