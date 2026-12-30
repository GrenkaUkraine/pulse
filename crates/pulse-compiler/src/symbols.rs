use pulse_core::variable::Variable;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub(crate) fn variable_names(variables: &[Variable]) -> HashMap<Uuid, String> {
    let bases: Vec<_> = variables
        .iter()
        .map(|variable| {
            let name = variable
                .name()
                .split('_')
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join("_");
            format!(
                "pulse_var_{}",
                if name.is_empty() { "value" } else { &name }
            )
        })
        .collect();
    let reserved: HashSet<_> = bases.iter().map(String::as_str).collect();
    let mut used = HashSet::new();
    variables
        .iter()
        .zip(&bases)
        .map(|(variable, base)| {
            let mut name = base.clone();
            if used.contains(&name) {
                let mut suffix = 2;
                loop {
                    name = format!("{base}_{suffix}");
                    if !used.contains(&name) && !reserved.contains(name.as_str()) {
                        break;
                    }
                    suffix += 1;
                }
            }
            used.insert(name.clone());
            (variable.id(), name)
        })
        .collect()
}
