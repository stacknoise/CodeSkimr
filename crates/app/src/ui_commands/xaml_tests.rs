//! Names in markup count as usages of the code behind (ADR 0156, step 1), through the path the
//! server takes: a page, its handlers and its bound members are not unused, a method nothing
//! names is.

use std::fs;

use serde_json::json;

use super::stats_tests::{names, ranking};
use super::tests::Fixture;

const PAGE: &str = r#"<Page x:Class="Demo.OrderPage"
      xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
      xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml">
  <StackPanel>
    <TextBlock Text="{x:Bind Model.Title, Mode=OneWay}" />
    <Button Click="OnSave" />
  </StackPanel>
</Page>
"#;

const BEHIND: &str = r#"namespace Demo;

public partial class OrderPage
{
    public OrderModel Model { get; } = new OrderModel();

    private void OnSave(object sender, object args) { }

    private void NeverNamed() { }
}

public class OrderModel
{
    public string Title { get; set; } = "";
}
"#;

#[test]
fn a_handler_and_a_bound_member_named_in_markup_are_not_unused() {
    let fixture = Fixture::installed(None);
    let app = fixture.root.path().join("app");
    fs::write(app.join("OrderPage.xaml"), PAGE).unwrap();
    fs::write(app.join("OrderPage.xaml.cs"), BEHIND).unwrap();
    let project = fixture.scanned();
    let answer = ranking(
        &fixture,
        project,
        &json!({ "ranking": "unused", "kinds": "functions" }),
    );
    let unused = names(&answer);
    assert!(unused.contains(&"NeverNamed"), "{answer}");
    assert!(!unused.contains(&"OnSave"), "{answer}");
}
