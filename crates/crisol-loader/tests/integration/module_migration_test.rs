use std::sync::{Arc, Mutex};

use crisol_core::{
    BoxFuture, Domain, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_loader::ModuleInstaller;
use crisol_module_base::BaseModule;
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, Module, ModuleMigration, OrmError, RegistryBuilder, SearchOptions};
use crisol_testkit::DisposableDatabase;
use sqlx::PgPool;

/// What the migrations of the test ran, in order.
type Journal = Arc<Mutex<Vec<String>>>;

/// 1.1.0 renames `note.text` to `body` before the schema follows the code.
struct RenameText {
    journal: Journal,
}

impl ModuleMigration for RenameText {
    fn version(&self) -> &str {
        "1.1.0"
    }

    fn pre<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            self.journal.lock().unwrap().push("1.1.0 pre".to_owned());
            let sql = format!(
                "ALTER TABLE {} RENAME COLUMN {} TO {}",
                SqlIdentifier::quote("note")?,
                SqlIdentifier::quote("text")?,
                SqlIdentifier::quote("body")?
            );
            environment
                .execute(SqlStatement::without_parameters(sql))
                .await?;
            Ok(())
        })
    }
}

/// 1.2.0 fills the new `title` from the body, through the ORM.
struct FillTitle {
    journal: Journal,
}

impl ModuleMigration for FillTitle {
    fn version(&self) -> &str {
        "1.2.0"
    }

    fn post<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            self.journal.lock().unwrap().push("1.2.0 post".to_owned());
            let notes = environment
                .search_read("note", &Domain::all(), &["body"], &SearchOptions::new())
                .await?;
            for note in notes {
                let id = note
                    .get("id")
                    .and_then(Value::as_integer)
                    .unwrap_or_default();
                let body = note
                    .get("body")
                    .and_then(Value::as_text)
                    .unwrap_or_default();
                let title: String = body.chars().take(5).collect();
                environment
                    .browse("note", vec![id])
                    .write(environment, FieldValues::new().with("title", title))
                    .await?;
            }
            Ok(())
        })
    }
}

/// A future version the installed manifest has not reached yet.
struct NotYet {
    journal: Journal,
}

impl ModuleMigration for NotYet {
    fn version(&self) -> &str {
        "2.0.0"
    }

    fn pre<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = environment;
        self.journal.lock().unwrap().push("2.0.0 pre".to_owned());
        Box::pin(async { Ok(()) })
    }
}

/// The `notes` module at some version, with the migrations it ships.
struct NotesModule {
    version: &'static str,
    journal: Journal,
}

impl Module for NotesModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("notes", self.version, "Notes").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        let model = ModelDefinition::new("note", "Note");
        let model = match self.version {
            "1.0.0" => model.field(FieldDefinition::char("text")),
            "1.1.0" => model.field(FieldDefinition::char("body")),
            _ => model
                .field(FieldDefinition::char("body"))
                .field(FieldDefinition::char("title")),
        };
        registry.model(model);
    }

    fn migrations(&self) -> Vec<Arc<dyn ModuleMigration>> {
        vec![
            Arc::new(FillTitle {
                journal: self.journal.clone(),
            }),
            Arc::new(NotYet {
                journal: self.journal.clone(),
            }),
            Arc::new(RenameText {
                journal: self.journal.clone(),
            }),
        ]
    }
}

async fn install(pool: &PgPool, module: &NotesModule) -> usize {
    let modules: Vec<&dyn Module> = vec![&BaseModule, module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["notes".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, pool).await.unwrap();
    let report = ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    report.migrations_run
}

fn notes(version: &'static str, journal: &Journal) -> NotesModule {
    NotesModule {
        version,
        journal: journal.clone(),
    }
}

#[tokio::test]
async fn migrations_run_once_in_version_order_between_the_installed_and_the_new_version() {
    let database = DisposableDatabase::create("loader_module_migrations").await;
    let pool = database.pool.clone();
    let journal = Journal::default();

    assert_eq!(
        install(&pool, &notes("1.0.0", &journal)).await,
        0,
        "a fresh install runs none"
    );
    let modules: Vec<&dyn Module> = vec![&BaseModule];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["base".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, &pool).await.unwrap();
    environment
        .execute(SqlStatement::without_parameters(
            "INSERT INTO \"note\" (\"text\") VALUES ('Hello world')".to_owned(),
        ))
        .await
        .unwrap();
    environment.commit().await.unwrap();

    assert_eq!(install(&pool, &notes("1.2.0", &journal)).await, 2);
    assert_eq!(*journal.lock().unwrap(), ["1.1.0 pre", "1.2.0 post"]);

    let module = notes("1.2.0", &journal);
    let modules: Vec<&dyn Module> = vec![&BaseModule, &module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["notes".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, &pool).await.unwrap();
    let rows = environment
        .search_read(
            "note",
            &Domain::all(),
            &["body", "title"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(rows[0].get("body"), Some(&Value::from("Hello world")));
    assert_eq!(rows[0].get("title"), Some(&Value::from("Hello")));
    environment.rollback().await.unwrap();

    assert_eq!(
        install(&pool, &notes("1.2.0", &journal)).await,
        0,
        "already at 1.2.0"
    );
    assert_eq!(journal.lock().unwrap().len(), 2);
}
