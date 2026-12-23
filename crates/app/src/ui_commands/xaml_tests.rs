//! Names in markup count as usages of the code behind (ADR 0156, step 1), through the path the
//! server takes: a page, its handlers and its bound members are not unused, a method nothing
//! names is.

use std::fs;

use serde_json::json;

use super::export_tests::PAGE as EXPORT_PAGE;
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
    public string Unnamed { get; set; } = "";
}
"#;

/// Puts the page and the code behind it into the project folder and scans it.
fn scan_page(fixture: &Fixture) -> u64 {
    let app = fixture.root.path().join("app");
    fs::write(app.join("OrderPage.xaml"), PAGE).unwrap();
    fs::write(app.join("OrderPage.xaml.cs"), BEHIND).unwrap();
    fixture.scanned()
}

#[test]
fn a_handler_and_a_bound_member_named_in_markup_are_not_unused() {
    let fixture = Fixture::installed(None);
    let project = scan_page(&fixture);
    let answer = ranking(
        &fixture,
        project,
        &json!({ "ranking": "unused", "kinds": "functions" }),
    );
    let unused = names(&answer);
    assert!(unused.contains(&"NeverNamed"), "{answer}");
    assert!(!unused.contains(&"OnSave"), "{answer}");
}

/// The qualified names of the symbols that something uses, from the data of the export page.
fn used_names(fixture: &Fixture, project: u64) -> Vec<String> {
    let data = fixture.data(project);
    let places = data["places"].as_object().unwrap();
    let mut used = Vec::new();
    for usage in data["usages"].as_object().unwrap().values() {
        for hit in usage["answer"]["incoming"]["hits"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let to = hit["to"].as_u64().unwrap().to_string();
            used.push(places[&to]["qualified_name"].as_str().unwrap().to_owned());
        }
    }
    used
}

#[test]
fn the_names_of_a_binding_path_are_used_and_a_member_nobody_names_is_not() {
    let fixture = Fixture::installed(Some(EXPORT_PAGE));
    let project = scan_page(&fixture);
    let used = used_names(&fixture, project);
    for name in [
        "Demo.OrderPage.Model",
        "Demo.OrderModel.Title",
        "Demo.OrderPage.OnSave",
    ] {
        assert!(used.iter().any(|used| used == name), "{name} in {used:?}");
    }
    assert!(
        !used.iter().any(|used| used == "Demo.OrderModel.Unnamed"),
        "{used:?}"
    );
}

const CONVERTER_PAGE: &str = r#"<Page xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
      xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
      xmlns:local="using:Demo">
  <Page.Resources>
    <local:TotalConverter x:Key="TotalConverter" />
  </Page.Resources>
</Page>
"#;

const CONVERTERS: &str = "namespace Demo;\n\npublic class TotalConverter\n{\n    public int Convert(int value) { return value; }\n}\n\npublic class LoneConverter\n{\n    public int Convert(int value) { return value; }\n}\n";

#[test]
fn a_converter_that_markup_names_as_an_element_is_used() {
    let fixture = Fixture::installed(None);
    let app = fixture.root.path().join("app");
    fs::write(app.join("Converters.xaml"), CONVERTER_PAGE).unwrap();
    fs::write(app.join("Converters.cs"), CONVERTERS).unwrap();
    let project = fixture.scanned();
    let answer = ranking(
        &fixture,
        project,
        &json!({ "ranking": "unused", "kinds": "types" }),
    );
    let unused = names(&answer);
    assert!(unused.contains(&"LoneConverter"), "{answer}");
    assert!(!unused.contains(&"TotalConverter"), "{answer}");
}

const EXTRA_PAGE: &str = r#"<Page xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
      xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
      xmlns:local="using:Demo">
  <StackPanel>
    <ListView ItemClick="OnItemClick" MouseDoubleClick="OnOpen" />
    <local:CardView Header="x" Text="{x:Static local:Limits.Max}" />
    <TextBlock Text="{Binding Mode=OneWay, Path=Total}" />
    <TextBlock Text="{local:Shout}" />
  </StackPanel>
</Page>
"#;

const EXTRA_CODE: &str = "namespace Demo;\n\npublic class CardView\n{\n    public string Header { get; set; } = \"\";\n    public string Unset { get; set; } = \"\";\n}\n\npublic static class Limits\n{\n    public const int Max = 3;\n}\n\npublic class ShoutExtension\n{\n    public int Provide() { return 1; }\n}\n\npublic partial class OtherPage\n{\n    public int Total { get; set; }\n    private void OnItemClick(object sender, object args) { }\n    private void OnOpen(object sender, object args) { }\n    private void NeverNamed() { }\n}\n";

#[test]
fn events_properties_constants_and_extensions_named_in_markup_are_used() {
    let fixture = Fixture::installed(Some(EXPORT_PAGE));
    let app = fixture.root.path().join("app");
    fs::write(app.join("Extra.xaml"), EXTRA_PAGE).unwrap();
    fs::write(app.join("Extra.cs"), EXTRA_CODE).unwrap();
    let project = fixture.scanned();
    let used = used_names(&fixture, project);
    for name in [
        "Demo.OtherPage.OnItemClick",
        "Demo.OtherPage.OnOpen",
        "Demo.CardView.Header",
        "Demo.Limits.Max",
        "Demo.OtherPage.Total",
        "Demo.ShoutExtension",
    ] {
        assert!(used.iter().any(|used| used == name), "{name} in {used:?}");
    }
    for name in ["Demo.CardView.Unset", "Demo.OtherPage.NeverNamed"] {
        assert!(!used.iter().any(|used| used == name), "{name} in {used:?}");
    }
}
