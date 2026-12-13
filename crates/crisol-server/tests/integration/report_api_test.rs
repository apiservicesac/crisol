use crate::support::TestServer;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use crisol_core::FieldValues;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn reports_list_for_their_model_and_print_records() {
    let server = TestServer::start("server_reports").await;
    let mut environment = server.database.environment().await;
    let file = crisol_orm::ModuleDataFile::new(
        "views/test_report.xml",
        r#"<crisol>
            <template id="test_contact_card_template"><t t-foreach="docs" t-as="doc"><h1 t-field="doc.name"/></t></template>
            <record id="test_contact_card" model="ir.actions.report">
                <field name="name">Contact Card</field>
                <field name="model">res.partner</field>
                <field name="report_name">base.test_contact_card_template</field>
                <field name="report_type">qweb-html</field>
                <field name="binding_model_id" ref="base.model_res_partner"/>
            </record>
            <record id="test_company_card" model="ir.actions.report">
                <field name="name">Company Card</field>
                <field name="model">res.partner</field>
                <field name="report_name">base.test_contact_card_template</field>
                <field name="binding_model_id" ref="base.model_res_partner"/>
                <field name="domain">[["is_company", "=", true]]</field>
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
            vec![FieldValues::new().with("name", "Ana <Lima>")],
        )
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();
    let cookie = server.login("admin", "admin-password").await;

    let (status, reports, _) = server
        .call(
            "GET",
            &format!("/api/v1/reports?model=res.partner&ids={partner}"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = reports
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|report| report["name"].as_str())
        .collect();
    assert_eq!(names, ["Contact Card"], "the company card needs a company");
    assert_eq!(reports[0]["xml_id"], "base.test_contact_card");
    assert_eq!(reports[0]["report_type"], "qweb-html");

    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/reports/print")
        .header(header::COOKIE, &cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "report": "base.test_contact_card", "converter": "html", "ids": [partner] })
                .to_string(),
        ))
        .unwrap();
    let response = server.router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "text/html");
    assert!(
        response.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .starts_with("inline; filename=\"Contact Card.html\"")
    );
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"<h1>Ana &lt;Lima&gt;</h1>");

    let (status, error, _) = server
        .call(
            "POST",
            "/api/v1/reports/print",
            Some(&cookie),
            json!({ "report": "base.test_company_card", "converter": "pdf", "ids": [partner] }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        error.to_string().contains("--paper-muncher-path"),
        "{error}"
    );

    let many: Vec<i64> = {
        let mut environment = server.database.environment().await;
        let ids = environment
            .create(
                "res.partner",
                (0..21)
                    .map(|number| FieldValues::new().with("name", format!("Contact {number}")))
                    .collect(),
            )
            .await
            .unwrap()
            .ids()
            .to_vec();
        environment.commit().await.unwrap();
        ids
    };
    let (status, queued, _) = server
        .call(
            "POST",
            "/api/v1/reports/print",
            Some(&cookie),
            json!({ "report": "base.test_contact_card", "converter": "pdf", "ids": many }),
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let job_id = queued["job_id"].as_i64().unwrap();
    let (status, job, _) = server
        .call(
            "GET",
            &format!("/api/v1/reports/jobs/{job_id}"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(job["state"], "pending");
    assert_eq!(job["ready"], false);
    let (status, _, _) = server
        .call(
            "GET",
            &format!("/api/v1/reports/jobs/{job_id}/content"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
