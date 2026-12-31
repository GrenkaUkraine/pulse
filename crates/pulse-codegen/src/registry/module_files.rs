use super::Registry;

impl Registry {
    pub fn module_files(
        &self,
        requested: &std::collections::BTreeSet<String>,
        backend: &str,
    ) -> Result<crate::module::ModuleFiles, String> {
        use std::collections::BTreeSet;
        fn visit(
            registry: &Registry,
            id: &str,
            visiting: &mut BTreeSet<String>,
            done: &mut BTreeSet<String>,
        ) -> Result<(), String> {
            if done.contains(id) {
                return Ok(());
            }
            if !visiting.insert(id.to_owned()) {
                return Err(format!("Cyclic module dependency: {id}"));
            }
            let module = registry
                .modules
                .get(id)
                .ok_or_else(|| format!("Unknown C++ module: {id}"))?;
            for dependency in &module.dependencies {
                visit(registry, dependency, visiting, done)?;
            }
            visiting.remove(id);
            done.insert(id.to_owned());
            Ok(())
        }
        let mut used = BTreeSet::new();
        for id in requested {
            visit(self, id, &mut BTreeSet::new(), &mut used)?;
        }
        let mut result = crate::module::ModuleFiles::default();
        let mut needs_arrays = false;
        for id in used {
            let module = &self.modules[&id];
            needs_arrays |= module.uses_arrays();
            if module
                .backend
                .as_ref()
                .is_some_and(|required| required != backend)
            {
                return Err(format!("Module {id} is unavailable for {backend}"));
            }
            result.headers.extend(module.headers.iter().cloned());
            result.libraries.extend(module.libraries.iter().cloned());
            if let Some(header) = &module.generated_header {
                result.headers.insert(header.clone());
                if result
                    .files
                    .insert(
                        format!("include/{header}"),
                        module.generated_header_source(),
                    )
                    .is_some()
                {
                    return Err(format!("Duplicate generated header: {header}"));
                }
            }
            for (header, asset) in &module.header_files {
                if result
                    .files
                    .insert(format!("include/{header}"), module.assets[asset].clone())
                    .is_some()
                {
                    return Err(format!("Duplicate module header: {header}"));
                }
            }
            for source in &module.sources {
                result.files.insert(
                    format!("src/pulse_generated/{id}/{source}"),
                    module.assets[source].clone(),
                );
            }
        }
        if needs_arrays {
            result.headers.insert("pulse/array.h".to_owned());
            if result
                .files
                .insert(
                    "include/pulse/array.h".to_owned(),
                    crate::module::ARRAY_HEADER.to_owned(),
                )
                .is_some()
            {
                return Err("Reserved module header: pulse/array.h".to_owned());
            }
        }
        Ok(result)
    }
}
