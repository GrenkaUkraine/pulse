use super::Context;
use std::collections::{BTreeMap, BTreeSet};

const MARKER: char = '\u{1f}';

pub(super) struct ReusableExpression {
    pub ty: &'static str,
    pub code: String,
}

pub(crate) struct ReuseScope<'a> {
    expressions: &'a [ReusableExpression],
    uses: BTreeMap<usize, u8>,
    resolved: BTreeMap<usize, String>,
}

impl Context<'_> {
    pub(super) fn remember_expression(&mut self, code: String, ty: &'static str) -> String {
        let index = self.reusable.len();
        self.reusable.push(ReusableExpression { ty, code });
        format!("{MARKER}{index}{MARKER}")
    }

    pub(crate) fn reuse_scope<'a>(
        &'a self,
        code: impl IntoIterator<Item = &'a str>,
    ) -> ReuseScope<'a> {
        let mut uses: BTreeMap<_, u8> = BTreeMap::new();
        let mut pending = BTreeSet::new();
        for fragment in code {
            for index in references(fragment) {
                let count = uses.entry(index).or_default();
                *count = (*count + 1).min(2);
                pending.insert(index);
            }
        }
        while let Some(index) = pending.pop_last() {
            for dependency in references(&self.reusable[index].code) {
                let count = uses.entry(dependency).or_default();
                *count = (*count + 1).min(2);
                pending.insert(dependency);
            }
        }
        ReuseScope {
            expressions: &self.reusable,
            uses,
            resolved: BTreeMap::new(),
        }
    }

    pub(super) fn render_local(&self, code: &str, indent: &str) -> String {
        let (declarations, code) = self.reuse_scope([code]).render(code);
        if declarations.is_empty() {
            code
        } else {
            format!(
                "{indent}{}\n{code}",
                declarations.join(&format!("\n{indent}"))
            )
        }
    }
}

impl ReuseScope<'_> {
    pub(crate) fn render(&mut self, code: &str) -> (Vec<String>, String) {
        let mut needed = BTreeSet::new();
        let mut pending: Vec<_> = references(code).collect();
        while let Some(index) = pending.pop() {
            if !self.resolved.contains_key(&index) && needed.insert(index) {
                pending.extend(references(&self.expressions[index].code));
            }
        }
        let mut declarations = Vec::new();
        for index in needed {
            let expression = &self.expressions[index];
            let code = self.expand(&expression.code);
            let rendered = if self.uses[&index] > 1 {
                let name = format!("pulse_expr_{}", index + 1);
                declarations.push(format!("const {} {name} = {code};", expression.ty));
                name
            } else {
                code
            };
            self.resolved.insert(index, rendered);
        }
        (declarations, self.expand(code))
    }

    fn expand(&self, code: &str) -> String {
        let mut output = String::new();
        for (offset, part) in code.split(MARKER).enumerate() {
            if offset % 2 == 0 {
                output.push_str(part);
            } else {
                output.push_str(&self.resolved[&marker_index(part)]);
            }
        }
        output
    }
}

// C++ literals escape control bytes, leaving this separator available for internal references.
fn references(code: &str) -> impl Iterator<Item = usize> + '_ {
    code.split(MARKER).skip(1).step_by(2).map(marker_index)
}

fn marker_index(value: &str) -> usize {
    value.parse().expect("generated expression reference")
}
