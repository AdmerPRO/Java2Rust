use std::collections::{BTreeMap, BTreeSet};

use super::{ClassInfo, Parser, Visibility, declarations::MethodInfo};
use crate::names::qualified_name;

impl Parser {
    pub(super) fn project_class(&self, name: &str) -> Result<&ClassInfo, String> {
        let class = self
            .project_classes
            .as_ref()
            .and_then(|classes| classes.get(name))
            .ok_or_else(|| format!("Unknown class: {name}"))?;
        if !class.public && class.package != self.current_package {
            return Err(format!(
                "Class {name} is not accessible from {}",
                self.current_class
            ));
        }
        Ok(class)
    }

    fn method_accessible(&self, owner: &ClassInfo, method: &MethodInfo) -> bool {
        match method.visibility {
            Visibility::Public => true,
            Visibility::Private => {
                qualified_name(&owner.package, &owner.name) == self.current_class
            }
            Visibility::Package | Visibility::Protected => owner.package == self.current_package,
        }
    }

    pub(super) fn project_method(&self, class: &str, method: &str) -> Result<MethodInfo, String> {
        let owner = self.project_class(class)?;
        let info = owner
            .methods
            .get(method)
            .ok_or_else(|| format!("Unknown project method: {class}.{method}"))?;
        if !self.method_accessible(owner, info) {
            return Err(format!(
                "Method {class}.{method} is not accessible from {}",
                self.current_class
            ));
        }
        Ok(info.clone())
    }

    pub(super) fn validate_imports(&self) -> Result<(), String> {
        let classes = self.project_classes.as_ref().unwrap();
        let mut single_types = BTreeMap::new();
        for import in &self.imports {
            if import.is_static {
                let (class_path, method) = if import.wildcard {
                    (&import.path[..], None)
                } else {
                    (&import.path[..import.path.len() - 1], import.path.last())
                };
                let class_name = class_path.join(".");
                let class = self.project_class(&class_name)?;
                if class.package.is_empty() {
                    return Err("Cannot import from the unnamed package".into());
                }
                if let Some(method) = method {
                    self.project_method(&class_name, method)?;
                }
            } else if import.wildcard {
                if !classes
                    .values()
                    .any(|class| class.package.starts_with(&import.path))
                {
                    return Err(format!(
                        "Unknown imported package: {}",
                        import.path.join(".")
                    ));
                }
            } else {
                let full = import.path.join(".");
                let class = self.project_class(&full)?;
                if class.package.is_empty() {
                    return Err("Cannot import from the unnamed package".into());
                }
                let name = &class.name;
                if single_types
                    .insert(name.clone(), full.clone())
                    .is_some_and(|previous| previous != full)
                    || (name == self.current_class.rsplit('.').next().unwrap()
                        && full != self.current_class)
                {
                    return Err(format!("Conflicting class imports for {name}"));
                }
            }
        }
        Ok(())
    }

    pub(super) fn resolve_class(&self, name: &str) -> Result<String, String> {
        if name.contains('.') {
            self.project_class(name)?;
            return Ok(name.to_owned());
        }
        if self.current_class.rsplit('.').next() == Some(name) {
            return Ok(self.current_class.clone());
        }
        // Explicit imports shadow other compilation units in the same package.
        for import in &self.imports {
            if !import.is_static
                && !import.wildcard
                && import.path.last().is_some_and(|last| last == name)
            {
                return Ok(import.path.join("."));
            }
        }
        let same_package = qualified_name(&self.current_package, name);
        if self
            .project_classes
            .as_ref()
            .unwrap()
            .contains_key(&same_package)
        {
            return Ok(same_package);
        }
        let candidates: BTreeSet<_> = self
            .imports
            .iter()
            .filter(|import| !import.is_static && import.wildcard)
            .map(|import| qualified_name(&import.path, name))
            .filter(|full| self.project_class(full).is_ok())
            .collect();
        self.unique_candidate(candidates, &format!("class {name}"))
    }

    pub(super) fn resolve_static_method(&self, name: &str) -> Result<String, String> {
        for wildcard in [false, true] {
            let candidates: BTreeSet<_> = self
                .imports
                .iter()
                .filter(|import| import.is_static && import.wildcard == wildcard)
                .filter_map(|import| {
                    let path = if wildcard {
                        &import.path[..]
                    } else if import.path.last().is_some_and(|last| last == name) {
                        &import.path[..import.path.len() - 1]
                    } else {
                        return None;
                    };
                    let class = path.join(".");
                    self.project_method(&class, name).ok().map(|_| class)
                })
                .collect();
            if !candidates.is_empty() {
                return self.unique_candidate(candidates, &format!("static method {name}"));
            }
        }
        Err(format!("Unknown method: {name}"))
    }

    fn unique_candidate(
        &self,
        candidates: BTreeSet<String>,
        description: &str,
    ) -> Result<String, String> {
        match candidates.len() {
            0 => Err(format!("Unknown {description}")),
            1 => Ok(candidates.into_iter().next().unwrap()),
            _ => Err(format!(
                "Ambiguous {description}: {}",
                candidates.into_iter().collect::<Vec<_>>().join(", ")
            )),
        }
    }
}
