//! Reading stack traces (ADR 0311): names, locations, limits and the debug output.

use codeskimr_domain::{
    FrameKind, MAX_TRACE_BYTES, MAX_TRACE_FRAMES, MAX_TRACE_LINE_BYTES, MAX_TRACE_LINES,
    StackLanguage, StackTrace,
};

fn read_as(text: &str, language: StackLanguage) -> StackTrace {
    StackTrace::read(text, Some(language)).unwrap_or(StackTrace {
        language,
        frames: Vec::new(),
        cut: false,
    })
}

fn csharp(text: &str) -> StackTrace {
    read_as(text, StackLanguage::CSharp)
}

fn java(text: &str) -> StackTrace {
    read_as(text, StackLanguage::Java)
}

#[test]
fn a_dotnet_frame_has_owner_member_parameters_file_and_line() {
    let trace = csharp(
        "   at Shop.Orders.OrderService.FindLine(Order order, String sku) in /build/src/Shop.Orders/OrderService.cs:line 88",
    );
    let frame = &trace.frames[0];
    assert_eq!(frame.owner, "Shop.Orders.OrderService");
    assert_eq!(frame.member, "FindLine");
    assert_eq!(frame.kind, FrameKind::Method);
    assert_eq!(
        frame.parameters.as_deref(),
        Some(&["Order".to_owned(), "String".to_owned()][..])
    );
    assert_eq!(
        frame.file.as_deref(),
        Some("/build/src/Shop.Orders/OrderService.cs")
    );
    assert_eq!(frame.line, Some(88));
    assert!(!frame.generated);
}

#[test]
fn a_dotnet_frame_without_symbols_has_no_file_and_no_line() {
    let trace = csharp("   at Shop.Orders.OrderService.FindLine(Order order, String sku)");
    assert_eq!(trace.frames[0].file, None);
    assert_eq!(trace.frames[0].line, None);
}

#[test]
fn a_windows_path_with_spaces_and_drive_letter_is_kept() {
    let trace =
        csharp(r"   at Shop.Core.Guard.Positive(Int32 value) in C:\build dir\src\Guard.cs:line 14");
    assert_eq!(
        trace.frames[0].file.as_deref(),
        Some(r"C:\build dir\src\Guard.cs")
    );
    assert_eq!(trace.frames[0].line, Some(14));
}

#[test]
fn an_async_state_machine_is_taken_back_to_its_method() {
    let trace = csharp(
        "   at Shop.Api.CheckoutController.<Pay>d__4.MoveNext() in /src/CheckoutController.cs:line 34",
    );
    let frame = &trace.frames[0];
    assert_eq!(frame.owner, "Shop.Api.CheckoutController");
    assert_eq!(frame.member, "Pay");
    assert!(frame.generated);
}

#[test]
fn a_lambda_is_taken_back_to_the_method_around_it() {
    let trace = csharp(
        "   at Shop.Orders.Order.<>c__DisplayClass8_0.<Find>b__0(OrderLine l) in /src/Order.cs:line 20",
    );
    let frame = &trace.frames[0];
    assert_eq!(frame.owner, "Shop.Orders.Order");
    assert_eq!(frame.member, "Find");
    assert!(frame.generated);
}

#[test]
fn a_top_level_statement_lambda_names_main() {
    let trace =
        csharp("   at Program.<>c__DisplayClass0_0.<<Main>$>b__32() in /src/Program.cs:line 39");
    assert_eq!(trace.frames[0].member, "Main");
}

#[test]
fn a_local_function_names_itself_and_the_method_around_it() {
    let trace = csharp(
        "   at Shop.Orders.Order.<Discounted>g__Apply|2_0(OrderLine l) in /src/Order.cs:line 24",
    );
    let frame = &trace.frames[0];
    assert_eq!(frame.member, "Apply");
    assert_eq!(frame.enclosing.as_deref(), Some("Discounted"));
}

#[test]
fn constructors_take_the_name_of_their_type() {
    let trace = csharp(
        "   at Shop.Orders.Order..ctor(String id) in /src/Order.cs:line 12\n   at Shop.Orders.Order..cctor()\n   at Shop.Payments.Repository`1..ctor()",
    );
    assert_eq!(trace.frames[0].kind, FrameKind::Constructor);
    assert_eq!(trace.frames[0].member, "Order");
    assert_eq!(trace.frames[0].owner, "Shop.Orders.Order");
    assert_eq!(trace.frames[1].kind, FrameKind::StaticConstructor);
    assert_eq!(trace.frames[2].owner, "Shop.Payments.Repository");
}

#[test]
fn generic_arity_and_method_arguments_are_taken_off() {
    let trace = csharp(
        "   at Shop.Payments.Repository`1.Put[TItem](String id, TItem item)\n   at System.Linq.Enumerable.First[TSource](IEnumerable`1 source, Func`2 predicate)",
    );
    assert_eq!(trace.frames[0].owner, "Shop.Payments.Repository");
    assert_eq!(trace.frames[0].member, "Put");
    assert_eq!(
        trace.frames[1].parameters.as_deref(),
        Some(&["IEnumerable".to_owned(), "Func".to_owned()][..])
    );
}

#[test]
fn property_accessors_name_the_property() {
    let trace = csharp("   at Shop.Orders.Order.get_Total() in /src/Order.cs:line 11");
    assert_eq!(trace.frames[0].member, "Total");
}

#[test]
fn text_that_is_no_frame_is_skipped() {
    let trace = csharp(
        "System.InvalidOperationException: boom\n--- End of stack trace from previous location ---\n   at Shop.A.B()\n",
    );
    assert_eq!(trace.frames.len(), 1);
}

#[test]
fn a_java_frame_has_package_types_member_and_file_path() {
    let trace =
        java("\tat com.google.gson.internal.bind.TypeAdapters$7.read(TypeAdapters.java:251)");
    let frame = &trace.frames[0];
    assert_eq!(frame.owner, "com.google.gson.internal.bind.TypeAdapters");
    assert_eq!(frame.member, "read");
    assert_eq!(
        frame.file.as_deref(),
        Some("com/google/gson/internal/bind/TypeAdapters.java")
    );
    assert_eq!(frame.line, Some(251));
    assert!(frame.anonymous);
    assert_eq!(frame.parameters, None);
}

#[test]
fn nested_classes_become_dotted_owners() {
    let trace = java("\tat org.shop.Order$Builder.build(Order.java:33)");
    assert_eq!(trace.frames[0].owner, "org.shop.Order.Builder");
    assert!(!trace.frames[0].anonymous);
}

#[test]
fn java_lambdas_constructors_and_initialisers_are_taken_back() {
    let trace = java(
        "\tat org.shop.Order.lambda$find$0(Order.java:20)\n\tat org.shop.Order.<init>(Order.java:12)\n\tat org.shop.Order.<clinit>(Order.java:5)",
    );
    assert_eq!(trace.frames[0].member, "find");
    assert!(trace.frames[0].generated);
    assert_eq!(trace.frames[1].kind, FrameKind::Constructor);
    assert_eq!(trace.frames[1].member, "Order");
    assert_eq!(trace.frames[2].kind, FrameKind::StaticConstructor);
}

#[test]
fn a_java_module_prefix_and_missing_sources_are_read() {
    let trace = java(
        "\tat java.base/java.util.ArrayList.get(ArrayList.java:427)\n\tat org.shop.Order.find(Unknown Source)\n\tat org.shop.Native.call(Native Method)",
    );
    assert_eq!(trace.frames[0].owner, "java.util.ArrayList");
    assert_eq!(trace.frames[1].file, None);
    assert_eq!(trace.frames[1].line, None);
    assert_eq!(trace.frames[2].file, None);
}

#[test]
fn the_language_is_found_from_the_frames() {
    let net = "System.Exception: x\n   at Shop.A.B(String s) in /a/B.cs:line 3\n";
    let jvm = "java.lang.IllegalStateException: x\n\tat org.shop.A.b(A.java:3)\n";
    assert_eq!(
        StackTrace::read(net, None).map(|trace| trace.language),
        Some(StackLanguage::CSharp)
    );
    assert_eq!(
        StackTrace::read(jvm, None).map(|trace| trace.language),
        Some(StackLanguage::Java)
    );
    assert!(StackTrace::read("nothing to see here", None).is_none());
}

#[test]
fn too_many_frames_are_cut_and_say_so() {
    let line = "   at Shop.A.B(String s) in /a/B.cs:line 3\n";
    let trace = csharp(&line.repeat(MAX_TRACE_FRAMES + 20));
    assert_eq!(trace.frames.len(), MAX_TRACE_FRAMES);
    assert!(trace.cut);
}

#[test]
fn too_many_lines_and_too_much_text_are_cut() {
    let lines = "\n".repeat(MAX_TRACE_LINES + 5);
    assert!(csharp(&lines).cut);
    let big = "x".repeat(MAX_TRACE_BYTES + 1);
    assert!(csharp(&big).cut);
}

#[test]
fn a_line_that_is_too_long_is_cut_at_a_character_border() {
    let long = format!(
        "   at Shop.A.B({}) in /a/B.cs:line 3",
        "é".repeat(MAX_TRACE_LINE_BYTES)
    );
    let trace = csharp(&long);
    assert!(trace.cut);
    assert_eq!(trace.frames.len(), 0);
}

#[test]
fn hostile_input_stays_fast() {
    let nested = format!("   at {}({}", "<".repeat(50_000), "[".repeat(50_000));
    let repeated = "   at A.B(".repeat(20_000);
    let started = std::time::Instant::now();
    let _ = csharp(&nested);
    let _ = java(&repeated);
    assert!(started.elapsed().as_secs() < 2);
}

/// The longest filler of the shapes below.
const LONGEST_FILLER: usize = 10;

/// A line of the longest accepted size, short of it by less than one filler.
fn longest_line(head: &str, repeated: &str, tail: &str) -> String {
    let room = MAX_TRACE_LINE_BYTES - head.len() - tail.len();
    format!("{head}{}{tail}", repeated.repeat(room / repeated.len()))
}

#[test]
fn the_longest_accepted_lines_of_the_costliest_shapes_stay_fast() {
    let csharp_shapes = [
        longest_line("   at Shop.A.B(", "x, ", ") in /a/B.cs:line 3"),
        longest_line("   at Shop.A.B<", "T,", ">(String s)"),
        longest_line("   at Shop.A.<", "<", ">b__0(String s)"),
        longest_line("   at Shop.", "A.<B>d__1.", "MoveNext()"),
        longest_line("   at Shop.A.B(", "[", ")"),
    ];
    let java_shapes = [
        longest_line("\tat shop.", "a.", "B.c(B.java:3)"),
        longest_line("\tat shop.A$", "1$", "c(B.java:3)"),
        longest_line("\tat shop.A.", "lambda$", "c(B.java:3)"),
        longest_line("\tat shop.A.c(", "(", ")"),
        longest_line("\tat ", "j@m/", "shop.A.c(B.java:3)"),
    ];
    for shape in csharp_shapes.iter().chain(&java_shapes) {
        assert!(shape.len() <= MAX_TRACE_LINE_BYTES, "{shape}");
        assert!(
            shape.len() + LONGEST_FILLER > MAX_TRACE_LINE_BYTES,
            "{shape}"
        );
    }
    // As many of them as the whole text may hold, so the cost of all lines counts.
    let lines = MAX_TRACE_BYTES / (MAX_TRACE_LINE_BYTES + 1);
    let csharp_text =
        format!("{}\n", csharp_shapes.join("\n")).repeat(lines / csharp_shapes.len() + 1);
    let java_text = format!("{}\n", java_shapes.join("\n")).repeat(lines / java_shapes.len() + 1);
    let started = std::time::Instant::now();
    let _ = csharp(&csharp_text);
    let _ = java(&java_text);
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
}

#[test]
fn debug_output_shows_counts_and_no_content() {
    let trace = csharp(
        "   at Secret.Customer.Name.Reveal(String token) in /home/jane/secret/Reveal.cs:line 3",
    );
    let shown = format!("{trace:?} {:?}", trace.frames[0]);
    assert!(!shown.contains("Secret"));
    assert!(!shown.contains("jane"));
    assert!(!shown.contains("token"));
}

#[test]
fn exactly_the_most_frames_followed_by_other_text_are_not_cut() {
    let line = "   at Shop.A.B(String s) in /a/B.cs:line 3\n";
    let text = format!(
        "{}--- End of stack trace ---\n",
        line.repeat(MAX_TRACE_FRAMES)
    );
    let trace = csharp(&text);
    assert_eq!(trace.frames.len(), MAX_TRACE_FRAMES);
    assert!(!trace.cut);
}

#[test]
fn a_stray_angle_bracket_does_not_hide_the_name_after_it() {
    let trace = csharp("   at Shop.Orders.Order.x>y.<Find>b__0(OrderLine l)");
    assert_eq!(trace.frames[0].member, "Find");
}
