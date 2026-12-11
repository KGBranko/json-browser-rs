use super::*;

impl Engine {
    pub(super) fn evaluate_property(
        &self,
        id: NodeId,
        property: Property,
        expr: &Expr,
    ) -> (String, BTreeSet<Dependency>) {
        let node = &self.nodes[id];
        let (mut value, mut reads) = self.evaluate(expr, node.item.as_ref());
        if property == Property::Enabled
            && value == "true"
            && let Kind::Button(Action::MoveItem { direction }) = &node.kind
        {
            let item = node.item.as_ref().expect("validated moveitem scope");
            let rows = &self.collection_indexes[&item.collection];
            reads.insert(Dependency::Collection(item.collection.clone()));
            value = direction
                .destination(rows[&item.key], rows.len())
                .is_some()
                .to_string();
        }
        (value, reads)
    }
    pub(super) fn evaluate(
        &self,
        expression: &Expr,
        item: Option<&ItemContext>,
    ) -> (String, BTreeSet<Dependency>) {
        let (value, reads) = self.evaluate_value(expression, item);
        (scalar_text(value), reads)
    }
    pub(super) fn evaluate_value(
        &self,
        expression: &Expr,
        item: Option<&ItemContext>,
    ) -> (Value, BTreeSet<Dependency>) {
        let mut reader = Reader {
            engine: self,
            item,
            reads: BTreeSet::new(),
        };
        let value = reader.eval(expression);
        (value, reader.reads)
    }
}
struct Reader<'a> {
    engine: &'a Engine,
    item: Option<&'a ItemContext>,
    reads: BTreeSet<Dependency>,
}
impl Reader<'_> {
    fn eval(&mut self, expr: &Expr) -> Value {
        match expr {
            Expr::String(s) => Value::String(s.clone()),
            Expr::Number(n) => Value::Number(n.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::State(key) => {
                self.reads.insert(Dependency::State(key.clone()));
                self.engine.state[key].clone()
            }
            Expr::Item(field) => {
                let item = self.item.expect("validated item scope");
                self.reads.insert(item.field(field));
                self.engine
                    .item_value(&item.collection, &item.key, field)
                    .unwrap()
                    .clone()
            }
            Expr::Count { collection, field } | Expr::Any { collection, field } => {
                self.reads
                    .insert(Dependency::Collection(collection.clone()));
                let schema = &self.engine.schemas[collection];
                let rows = self.engine.state[collection].as_array().unwrap();
                let mut matching = rows.iter().filter(|row| {
                    field.as_ref().is_none_or(|field| {
                        self.reads.insert(Dependency::Item {
                            collection: collection.clone(),
                            key: row[&schema.key].as_str().unwrap().into(),
                            field: field.clone(),
                        });
                        row[field].as_bool().unwrap()
                    })
                });
                match expr {
                    Expr::Any { .. } => Value::Bool(matching.next().is_some()),
                    _ if field.is_none() => Value::Number(rows.len().into()),
                    _ => Value::Number(matching.count().into()),
                }
            }
            Expr::Has { collection, key } => {
                let key = self.eval(key);
                self.reads
                    .insert(Dependency::Collection(collection.clone()));
                Value::Bool(
                    self.engine.collection_indexes[collection].contains_key(key.as_str().unwrap()),
                )
            }
            Expr::Equal(left, right) => Value::Bool(self.eval(left) == self.eval(right)),
            Expr::Nonblank(text) => Value::Bool(
                !self
                    .eval(text)
                    .as_str()
                    .expect("validated string expression")
                    .trim()
                    .is_empty(),
            ),
            Expr::Concat(parts) => {
                let mut output = String::new();
                for part in parts {
                    output.push_str(&scalar_text(self.eval(part)));
                }
                Value::String(output)
            }
            Expr::If {
                condition,
                then_value,
                else_value,
            } => {
                let branch = if self
                    .eval(condition)
                    .as_bool()
                    .expect("validated boolean condition")
                {
                    then_value
                } else {
                    else_value
                };
                self.eval(branch)
            }
        }
    }
}
