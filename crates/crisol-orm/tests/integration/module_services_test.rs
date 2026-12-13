use crisol_core::ModuleManifest;
use crisol_orm::{Module, RegistryBuilder};

#[derive(Debug, PartialEq, Eq)]
struct Greeting(&'static str);

#[derive(Debug, PartialEq, Eq)]
struct Listener(&'static str);

struct ServicesModule {
    name: &'static str,
    depends: Vec<String>,
    greeting: &'static str,
}

impl Module for ServicesModule {
    fn manifest(&self) -> ModuleManifest {
        let mut manifest = ModuleManifest::new(self.name, "1.0.0", self.name);
        manifest.depends = self.depends.clone();
        manifest
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.provide(Greeting(self.greeting));
        registry.contribute(Listener(self.name));
    }
}

#[test]
fn a_later_module_replaces_a_service_and_adds_to_the_contributions() {
    let first = ServicesModule {
        name: "first",
        depends: Vec::new(),
        greeting: "hello",
    };
    let second = ServicesModule {
        name: "second",
        depends: vec!["first".to_owned()],
        greeting: "welcome",
    };
    let registry = RegistryBuilder::build(&[&first, &second], &["second".to_owned()]).unwrap();
    assert_eq!(registry.service::<Greeting>(), Some(&Greeting("welcome")));
    assert_eq!(
        registry.contributions::<Listener>(),
        &[Listener("first"), Listener("second")]
    );
    assert_eq!(registry.service::<Listener>(), None);
}

#[test]
fn a_registry_without_the_service_answers_nothing() {
    let registry = RegistryBuilder::build(&[], &[]).unwrap();
    assert_eq!(registry.service::<Greeting>(), None);
    assert!(registry.contributions::<Listener>().is_empty());
}
