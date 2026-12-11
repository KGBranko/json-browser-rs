use super::*;
use json_browser_protocol::{Collection, MoveDirection, SortOrder, same_scalar_type};
use std::cmp::Ordering;

/// Typed keys prevent record fields from colliding with literal top-level state names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dependency {
    State(String),
    Collection(String),
    Item {
        collection: String,
        key: String,
        field: String,
    },
}
impl From<&str> for Dependency {
    fn from(key: &str) -> Self {
        Self::State(key.into())
    }
}
impl From<String> for Dependency {
    fn from(key: String) -> Self {
        Self::State(key)
    }
}

#[derive(Debug, Clone)]
pub struct ItemContext {
    pub repeat: NodeId,
    pub collection: String,
    pub key: String,
}
impl ItemContext {
    pub fn field(&self, field: &str) -> Dependency {
        Dependency::Item {
            collection: self.collection.clone(),
            key: self.key.clone(),
            field: field.into(),
        }
    }
}
pub(super) struct Repeated {
    pub(super) collection: String,
    pub(super) template: Node,
    rows: HashMap<String, NodeId>,
}

impl Engine {
    pub fn repeat_collection(&self, id: NodeId) -> Option<&str> {
        self.repeats
            .get(&id)
            .map(|repeat| repeat.collection.as_str())
    }

    pub fn find_repeated(&self, repeat: NodeId, key: &str, author_id: &str) -> Option<NodeId> {
        self.scoped_ids
            .get(&(repeat, key.into(), author_id.into()))
            .copied()
    }
    pub fn item_value(&self, collection: &str, key: &str, field: &str) -> Option<&Value> {
        let index = self.collection_indexes.get(collection)?.get(key)?;
        self.state
            .get(collection)?
            .as_array()?
            .get(*index)?
            .get(field)
    }
    fn record_keys(&self, collection: &str) -> Vec<String> {
        let schema = &self.schemas[collection];
        self.state[collection]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row[&schema.key].as_str().unwrap().into())
            .collect()
    }
    pub(super) fn rebuild_indexes(&mut self) {
        for (name, schema) in &self.schemas {
            self.collection_indexes
                .insert(name.clone(), index(&self.state[name], schema));
        }
    }
    pub(super) fn initialize_repeat(&mut self, id: NodeId, collection: String, template: Node) {
        let mut rows = HashMap::new();
        for key in self.record_keys(&collection) {
            let context = ItemContext {
                repeat: id,
                collection: collection.clone(),
                key: key.clone(),
            };
            let row = self.instantiate_scoped(template.clone(), Some(id), Some(context));
            self.nodes[id].children.push(row);
            rows.insert(key, row);
        }
        self.repeats.insert(
            id,
            Repeated {
                collection,
                template,
                rows,
            },
        );
    }
    fn reconcile_repeat(&mut self, id: NodeId) {
        let mut repeat = self.repeats.remove(&id).unwrap();
        let keys = self.record_keys(&repeat.collection);
        let new_keys: BTreeSet<_> = keys.iter().cloned().collect();
        let removed_keys: Vec<_> = repeat
            .rows
            .keys()
            .filter(|key| !new_keys.contains(*key))
            .cloned()
            .collect();
        for key in removed_keys {
            let row = repeat.rows.remove(&key).unwrap();
            let mut removed = vec![];
            self.delete_nodes(row, &mut removed);
            self.metrics.nodes_removed_for_last_change.extend(&removed);
            self.dirty.structural.push(StructuralChange::Removed {
                parent: id,
                nodes: removed,
            });
        }
        for key in &keys {
            if !repeat.rows.contains_key(key) {
                let context = ItemContext {
                    repeat: id,
                    collection: repeat.collection.clone(),
                    key: key.clone(),
                };
                let row = self.instantiate_scoped(repeat.template.clone(), Some(id), Some(context));
                repeat.rows.insert(key.clone(), row);
                self.dirty.structural.push(StructuralChange::Attached {
                    parent: id,
                    node: row,
                });
            }
        }
        let children: Vec<_> = keys.iter().map(|key| repeat.rows[key]).collect();
        if self.nodes[id].children != children {
            self.nodes[id].children = children;
            self.dirty
                .structural
                .push(StructuralChange::Reordered { parent: id });
            self.dirty_ancestors(id);
            self.dirty.paint.insert(id);
            self.dirty.hit_test.insert(id);
        }
        self.repeats.insert(id, repeat);
    }
    fn notify(&mut self, dependencies: BTreeSet<Dependency>) {
        // A binding reading several changed fields still evaluates only once.
        let subscribers: BTreeSet<_> = dependencies
            .iter()
            .flat_map(|key| self.subscribers_for(key))
            .collect();
        let fresh: BTreeSet<_> = self
            .metrics
            .nodes_created_for_last_change
            .iter()
            .copied()
            .collect();
        for id in subscribers {
            if !fresh.contains(&self.bindings[id].target) {
                self.reevaluate(id);
            }
        }
    }
    pub(super) fn replace_collection(
        &mut self,
        name: &str,
        value: Value,
    ) -> Result<MutationResult, Error> {
        self.write_states([(name.to_owned(), value)].into_iter().collect())
    }

    /// Validate every destination before mutation. All values and indexes commit
    /// before keyed reconciliation/new binding evaluation or notification.
    pub fn write_states(&mut self, values: Map<String, Value>) -> Result<MutationResult, Error> {
        self.begin_change();
        for (name, value) in &values {
            self.validate_state_write(name, value)?;
        }
        let mut changed = BTreeSet::new();
        let mut membership = BTreeSet::new();
        let mut state_changed = false;
        for (name, value) in values {
            if self.state[&name] == value {
                continue;
            }
            state_changed = true;
            if let Some(schema) = self.schemas.get(&name) {
                let new_index = index(&value, schema);
                let old_index = &self.collection_indexes[&name];
                let old_keys = self.record_keys(&name);
                let new_keys: Vec<String> = value
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| row[&schema.key].as_str().unwrap().into())
                    .collect();
                if old_keys != new_keys {
                    changed.insert(Dependency::Collection(name.clone()));
                    membership.insert(name.clone());
                }
                for (key, old_position) in old_index {
                    for field in schema.fields.keys() {
                        let old = &self.state[&name][*old_position][field];
                        let next = new_index.get(key).map(|position| &value[*position][field]);
                        if next != Some(old) {
                            changed.insert(Dependency::Item {
                                collection: name.clone(),
                                key: key.clone(),
                                field: field.clone(),
                            });
                        }
                    }
                }
                self.collection_indexes.insert(name.clone(), new_index);
            } else {
                changed.insert(Dependency::State(name.clone()));
                self.component_events.state_changed(&name);
                self.pilot_changed(&name);
                if let Some(pending) = &mut self.pending_calculation
                    && pending.output == name
                {
                    pending.output_changed = true;
                }
            }
            if self.persistent_defaults.contains_key(&name) {
                self.persistent_revision += 1;
            }
            self.state.insert(name, value);
            self.metrics.state_write_count += 1;
        }
        let repeats: Vec<_> = if membership.is_empty() {
            Vec::new()
        } else {
            self.repeats
                .iter()
                .filter(|(_, repeat)| membership.contains(&repeat.collection))
                .map(|(id, _)| *id)
                .collect()
        };
        let structure_changed = !repeats.is_empty();
        for id in repeats {
            self.reconcile_repeat(id);
        }
        self.notify(changed);
        Ok(MutationResult {
            state_changed,
            view_changed: structure_changed
                || !self
                    .metrics
                    .nodes_with_changed_computed_properties
                    .is_empty(),
        })
    }
    /// O(1) record lookup and exact field notifications; no array-wide reconciliation.
    pub fn write_item(
        &mut self,
        collection: &str,
        key: &str,
        field: &str,
        value: Value,
    ) -> Result<MutationResult, Error> {
        self.begin_change();
        let schema = self
            .schemas
            .get(collection)
            .ok_or_else(|| Error(format!("collection {collection:?}: unknown collection")))?;
        let expected = schema
            .fields
            .get(field)
            .ok_or_else(|| Error(format!("item.{field}: unknown field or immutable key")))?;
        if !same_scalar_type(expected, &value)
            || value.as_str().is_some_and(|s| {
                s.chars()
                    .any(|c| !json_browser_protocol::is_textarea_character(c))
            })
        {
            return Err(Error(format!(
                "item.{field}: requires the declared scalar type; only LF control characters are allowed"
            )));
        }
        self.validate_control_dependency(
            &Dependency::Item {
                collection: collection.into(),
                key: key.into(),
                field: field.into(),
            },
            &value,
        )?;
        let position = *self.collection_indexes[collection]
            .get(key)
            .ok_or_else(|| Error(format!("item {key:?}: unknown key")))?;
        let slot = &mut self.state.get_mut(collection).unwrap()[position][field];
        if *slot == value {
            return Ok(MutationResult::default());
        }
        *slot = value;
        if self.persistent_defaults.contains_key(collection) {
            self.persistent_revision += 1;
        }
        self.metrics.state_write_count += 1;
        self.notify(BTreeSet::from([Dependency::Item {
            collection: collection.into(),
            key: key.into(),
            field: field.into(),
        }]));
        Ok(MutationResult {
            state_changed: true,
            view_changed: !self
                .metrics
                .nodes_with_changed_computed_properties
                .is_empty(),
        })
    }
    pub fn insert_item(
        &mut self,
        collection: &str,
        values: Map<String, Value>,
    ) -> Result<MutationResult, Error> {
        self.insert_item_with_reset(collection, values, &[])
    }

    pub(super) fn insert_item_with_reset(
        &mut self,
        collection: &str,
        values: Map<String, Value>,
        reset_state: &[String],
    ) -> Result<MutationResult, Error> {
        self.begin_change();
        let schema = self
            .schemas
            .get(collection)
            .ok_or_else(|| Error(format!("collection {collection:?}: unknown collection")))?;
        if values
            .keys()
            .any(|field| !schema.fields.contains_key(field))
        {
            return Err(Error("insert: unknown field or immutable key".into()));
        }
        let mut record = schema.fields.clone();
        record.extend(values);
        let mut next_key = self.next_item_key;
        let key = loop {
            let key = format!("item-{next_key}");
            next_key = next_key
                .checked_add(1)
                .ok_or_else(|| Error("insert: item key space exhausted".into()))?;
            if !self.collection_indexes[collection].contains_key(&key) {
                break key;
            }
        };
        record.insert(schema.key.clone(), Value::String(key));
        let mut next = self.state[collection].clone();
        next.as_array_mut().unwrap().push(Value::Object(record));
        let mut writes: Map<_, _> = reset_state
            .iter()
            .map(|key| (key.clone(), self.scalar_defaults[key].clone()))
            .collect();
        writes.insert(collection.to_owned(), next);
        let result = self.write_states(writes)?;
        self.next_item_key = next_key;
        Ok(result)
    }
    pub fn remove_item(&mut self, collection: &str, key: &str) -> Result<MutationResult, Error> {
        self.begin_change();
        let position = self
            .collection_indexes
            .get(collection)
            .and_then(|rows| rows.get(key))
            .copied()
            .ok_or_else(|| {
                Error(format!(
                    "removeitem: unknown collection/key {collection:?}/{key:?}"
                ))
            })?;
        let mut next = self.state[collection].clone();
        next.as_array_mut().unwrap().remove(position);
        self.replace_collection(collection, next)
    }
    pub(super) fn move_item(
        &mut self,
        collection: &str,
        index: usize,
        direction: MoveDirection,
    ) -> Result<MutationResult, Error> {
        let rows = self.state[collection].as_array().unwrap();
        let Some(target) = direction.destination(index, rows.len()) else {
            return Ok(MutationResult::default());
        };
        let mut next = rows.clone();
        next.swap(index, target);
        self.replace_collection(collection, Value::Array(next))
    }
    pub(super) fn sort_items(
        &mut self,
        collection: &str,
        field: &str,
        order: &SortOrder,
    ) -> Result<MutationResult, Error> {
        let mut rows = self.state[collection].as_array().unwrap().clone();
        rows.sort_by(|a, b| {
            let ordering = match (&a[field], &b[field]) {
                (Value::String(a), Value::String(b)) => a.cmp(b),
                (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
                (Value::Number(a), Value::Number(b)) => compare_numbers(a, b),
                _ => unreachable!("collection fields have a single validated scalar type"),
            };
            match order {
                SortOrder::Ascending => ordering,
                SortOrder::Descending => ordering.reverse(),
            }
        });
        self.replace_collection(collection, Value::Array(rows))
    }
}

fn compare_numbers(a: &Number, b: &Number) -> Ordering {
    // When conversion rounds a large integer to the same float, compare the exact
    // integer to that float's integral value. JSON numbers are finite.
    let compare_mixed = |integer: i128, float: f64| {
        (integer as f64)
            .partial_cmp(&float)
            .unwrap()
            .then_with(|| integer.cmp(&(float as i128)))
    };
    match (a.as_i128(), b.as_i128()) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(a), None) => compare_mixed(a, b.as_f64().unwrap()),
        (None, Some(b)) => compare_mixed(b, a.as_f64().unwrap()).reverse(),
        (None, None) => a
            .as_f64()
            .unwrap()
            .partial_cmp(&b.as_f64().unwrap())
            .unwrap(),
    }
}
fn index(value: &Value, schema: &Collection) -> HashMap<String, usize> {
    value
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, row)| (row[&schema.key].as_str().unwrap().into(), index))
        .collect()
}
