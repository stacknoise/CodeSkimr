//! Drafts of bridge rules from route attributes in code.

use crate::bridge_routes::drafts_from_code;

fn names(path: &str, text: &str) -> Vec<(String, String, String)> {
    drafts_from_code(path, text)
        .drafts
        .iter()
        .map(|rule| {
            (
                rule.name.clone(),
                rule.contract.clone(),
                rule.provider.symbols[0].clone(),
            )
        })
        .collect()
}

fn one(name: &str, contract: &str, symbol: &str) -> (String, String, String) {
    (name.to_owned(), contract.to_owned(), symbol.to_owned())
}

#[test]
fn csharp_attributes_name_the_method_and_the_handler() {
    let text = "[ApiController]\npublic class C {\n  [HttpGet(\"/orders/{id}\")]\n  [Authorize]\n  public async Task<Order> GetOrder(int id) { }\n  [HttpGet]\n  public int NoRoute() { }\n}";
    let found = drafts_from_code("src/C.cs", text);
    assert_eq!(
        names("src/C.cs", text),
        [one("attr-get-orders-id", "GET /orders/{id}", "*.GetOrder")]
    );
    assert_eq!(found.skipped, 1, "an attribute without a route is skipped");
    assert_eq!(found.drafts[0].provider.language.as_deref(), Some("csharp"));
    assert_eq!(found.drafts[0].provider.paths, ["src/C.cs"]);
    assert!(
        !found.drafts[0].consumer.is_valid(),
        "the client side stays empty"
    );
}

#[test]
fn java_and_kotlin_mappings_are_read() {
    let java = "@PostMapping(value = \"/orders\")\n// note\npublic Order create(Order order) {}\n@RequestMapping(\"/x\")\npublic void other() {}";
    assert_eq!(
        names("A.java", java),
        [one("attr-post-orders", "POST /orders", "*.create")]
    );
    let kotlin = "@DeleteMapping(\"/orders/{id}\")\nsuspend fun remove(id: Long) {}";
    assert_eq!(
        names("A.kt", kotlin),
        [one(
            "attr-delete-orders-id",
            "DELETE /orders/{id}",
            "*.remove"
        )]
    );
}

#[test]
fn rust_and_python_attributes_are_read() {
    let rust = "#[get(\"/orders\")]\n#[tracing::instrument]\npub async fn list_orders() {}\n#[derive(Debug)]\nstruct S;";
    assert_eq!(
        names("a.rs", rust),
        [one("attr-get-orders", "GET /orders", "*.list_orders")]
    );
    let python = "@app.put('/orders/<id>')\n@login_required\nasync def update(id):\n    pass\n@cache.get(\"k\")\ndef cached(): pass";
    let found = names("a.py", python);
    assert_eq!(
        found[0],
        one("attr-put-orders-id", "PUT /orders/<id>", "*.update")
    );
    assert_eq!(
        found.len(),
        2,
        "a decorator that is no route may match, as a draft"
    );
}

#[test]
fn files_of_other_languages_and_texts_without_attributes_give_nothing() {
    assert_eq!(
        drafts_from_code("a.ts", "@Get('/x')\nfoo() {}").drafts,
        Vec::new()
    );
    assert_eq!(drafts_from_code("a.rs", "fn main() {}").skipped, 0);
}
