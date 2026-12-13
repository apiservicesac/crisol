use crisol_hooks::RoutePath;

#[test]
fn a_route_path_matches_its_parameters_by_segment() {
    let parameters = RoutePath::matches("/reports/jobs/{id}/content", "/reports/jobs/41/content")
        .expect("the path matches");
    assert_eq!(parameters.get("id").map(String::as_str), Some("41"));
    assert_eq!(
        RoutePath::matches("/reports/jobs/{id}", "/reports/jobs/41/content"),
        None
    );
    assert_eq!(
        RoutePath::matches("/reports/jobs/{id}", "/reports/jobs/"),
        None
    );
    assert_eq!(
        RoutePath::matches("/navigation", "/navigation").map(|found| found.len()),
        Some(0)
    );
    assert_eq!(
        RoutePath::parameter_names("/reports/jobs/{id}/content").collect::<Vec<_>>(),
        ["id"]
    );
}
