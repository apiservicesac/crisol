use crate::support::TestServer;
use axum::http::StatusCode;
use crisol_core::FieldValues;
use serde_json::{Value, json};

#[tokio::test]
async fn the_actions_menu_lists_bound_actions_and_runs_them() {
    let server = TestServer::start("server_server_actions").await;
    let mut environment = server.database.environment().await;
    let file = crisol_orm::ModuleDataFile::new(
        "data/test_server_actions.xml",
        r#"<crisol>
            <record id="test_move_to_cusco" model="ir.actions.server">
                <field name="name">Move to Cusco</field>
                <field name="model_id" ref="base.model_res_partner"/>
                <field name="binding_model_id" ref="base.model_res_partner"/>
                <field name="state">object_write</field>
                <field name="update_field_id" ref="base.field_res_partner__city"/>
                <field name="value">Cusco</field>
            </record>
            <record id="test_form_only" model="ir.actions.server">
                <field name="name">Form only</field>
                <field name="model_id" ref="base.model_res_partner"/>
                <field name="binding_model_id" ref="base.model_res_partner"/>
                <field name="binding_view_types">form</field>
                <field name="state">multi</field>
            </record>
            <record id="test_unbound" model="ir.actions.server">
                <field name="name">Not in the menu</field>
                <field name="model_id" ref="base.model_res_partner"/>
                <field name="state">multi</field>
            </record>
        </crisol>"#,
    );
    crisol_loader::DataFileLoader::load(
        &mut environment,
        "base",
        &file,
        &mut crisol_loader::LoadedIdentifiers::new(),
    )
    .await
    .unwrap();
    let partner = environment
        .create(
            "res.partner",
            vec![FieldValues::new().with("name", "Andina Textiles")],
        )
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();
    let cookie = server.login("admin", "admin-password").await;

    let (status, actions, _) = server
        .call(
            "GET",
            "/api/v1/server-actions?model=res.partner&view_type=list",
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = actions
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|action| action["name"].as_str())
        .collect();
    assert_eq!(names, ["Move to Cusco"]);
    assert_eq!(actions[0]["xml_id"], "base.test_move_to_cusco");

    let (_, form_actions, _) = server
        .call(
            "GET",
            "/api/v1/server-actions?model=res.partner&view_type=form",
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(form_actions.as_array().unwrap().len(), 2);

    let (status, _, _) = server
        .call(
            "GET",
            "/api/v1/server-actions?model=res.partner&view_type=kanban",
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let action_id = actions[0]["id"].as_i64().unwrap();
    let (status, answer, _) = server
        .call(
            "POST",
            "/api/v1/models/ir.actions.server/call/run",
            Some(&cookie),
            json!({ "ids": [action_id], "arguments": { "active_model": "res.partner", "active_ids": [partner] } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let (_, records, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/read",
            Some(&cookie),
            json!({ "ids": [partner], "fields": ["city"] }),
        )
        .await;
    assert_eq!(records["records"][0]["city"], "Cusco");
}
