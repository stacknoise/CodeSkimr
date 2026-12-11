// Generated from patterns/*.toml by tools/codegen. Do not edit.

import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Lesson } from "./types";

/** The lessons of the page, in the order of the list. */
export const LESSONS: readonly Lesson[] = [
  {
    id: "abstract-factory",
    category: "creation",
    title: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_TITLE,
    summary: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_SUMMARY,
    when: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_WHEN,
    whenNot: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 39, y: 26, w: 102, title: "Caller", sub: "needs a button", dashed: true },
        { id: "iface", x: 240, y: 26, w: 110, title: "WidgetFactory", sub: "button()", dashed: false },
        { id: "dark", x: 447, y: 26, w: 96, title: "DarkFactory", sub: "button", dashed: false },
        { id: "button", x: 247, y: 166, w: 76, title: "Button", sub: "draw()", dashed: false },
        { id: "dbtn", x: 450, y: 166, w: 90, title: "DarkButton", sub: "draw", dashed: false },
      ],
      edges: [
        { id: "uses", path: "M141 46H238", label: null },
        { id: "is", path: "M447 46H352", label: null },
        { id: "makes", path: "M495 66V164", label: { x: 500, y: 118, key: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_EDGE_MAKES } },
        { id: "isb", path: "M450 186H325", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_1_TEXT, showBefore: true, nodes: ["client"], edges: [], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_2_TEXT, showBefore: false, nodes: ["iface", "button", "client"], edges: ["uses"], lines: { rust: [1, 7], typescript: [1, 7], python: [1, 5] } },
      { title: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_3_TEXT, showBefore: false, nodes: ["dbtn", "button"], edges: ["isb"], lines: { rust: [9, 13], typescript: [9, 11], python: [7, 9] } },
      { title: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_4_TEXT, showBefore: false, nodes: ["dark", "iface", "dbtn"], edges: ["is", "makes"], lines: { rust: [15, 19], typescript: [13, 15], python: [11, 13] } },
      { title: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_STEP_5_TEXT, showBefore: false, nodes: ["iface", "dark", "button", "dbtn"], edges: ["is", "makes", "isb"], lines: { rust: [1, 19], typescript: [1, 15], python: [1, 13] } },
    ],
    code: {
      rust: { before: "fn draw_button(dark: bool) -> String {\n    if dark { \"dark button\".to_string() } else { \"light button\".to_string() }\n}", after: "pub trait Button {\n    fn draw(&self) -> String;\n}\n\npub trait WidgetFactory {\n    fn button(&self) -> Box<dyn Button>;\n}\n\npub struct DarkButton;\n\nimpl Button for DarkButton {\n    fn draw(&self) -> String { \"dark button\".to_string() }\n}\n\npub struct DarkFactory;\n\nimpl WidgetFactory for DarkFactory {\n    fn button(&self) -> Box<dyn Button> { Box::new(DarkButton) }\n}" },
      typescript: { before: "function drawButton(dark: boolean): string {\n  return dark ? \"dark button\" : \"light button\";\n}", after: "interface Button {\n  draw(): string;\n}\n\ninterface WidgetFactory {\n  button(): Button;\n}\n\nclass DarkButton implements Button {\n  draw(): string { return \"dark button\"; }\n}\n\nclass DarkFactory implements WidgetFactory {\n  button(): Button { return new DarkButton(); }\n}" },
      python: { before: "def draw_button(dark):\n    return \"dark button\" if dark else \"light button\"", after: "class Button(Protocol):\n    def draw(self) -> str: ...\n\nclass WidgetFactory(Protocol):\n    def button(self) -> Button: ...\n\nclass DarkButton:\n    def draw(self) -> str:\n        return \"dark button\"\n\nclass DarkFactory:\n    def button(self) -> Button:\n        return DarkButton()" },
    },
    tryout: {
      event: "draw the window",
      parts: [
        { id: "dark", name: "DarkFactory", on: true, log: "dark button", note: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_PART_DARK },
        { id: "light", name: "LightFactory", on: false, log: "light button", note: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_PART_LIGHT },
        { id: "checkbox", name: "Checkbox in the kit", on: false, log: "dark checkbox", note: I18N_KEYS.PATTERNS_ABSTRACT_FACTORY_PART_CHECKBOX },
      ],
    },
  },
  {
    id: "adapter",
    category: "structure",
    title: I18N_KEYS.PATTERNS_ADAPTER_TITLE,
    summary: I18N_KEYS.PATTERNS_ADAPTER_SUMMARY,
    when: I18N_KEYS.PATTERNS_ADAPTER_WHEN,
    whenNot: I18N_KEYS.PATTERNS_ADAPTER_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 52, y: 26, w: 76, title: "Caller", sub: "log(msg)", dashed: true },
        { id: "iface", x: 247, y: 26, w: 76, title: "Logger", sub: "log(msg)", dashed: false },
        { id: "adapter", x: 418, y: 26, w: 144, title: "PrinterAdapter", sub: "log, calls print_text", dashed: false },
        { id: "legacy", x: 433, y: 166, w: 114, title: "LegacyPrinter", sub: "print_text(text)", dashed: false },
      ],
      edges: [
        { id: "calls", path: "M128 46H245", label: null },
        { id: "is", path: "M418 46H325", label: null },
        { id: "wraps", path: "M490 66V164", label: { x: 495, y: 118, key: I18N_KEYS.PATTERNS_ADAPTER_EDGE_WRAPS } },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_ADAPTER_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_ADAPTER_STEP_1_TEXT, showBefore: true, nodes: ["client", "legacy"], edges: [], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_ADAPTER_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_ADAPTER_STEP_2_TEXT, showBefore: false, nodes: ["iface", "client"], edges: ["calls"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_ADAPTER_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_ADAPTER_STEP_3_TEXT, showBefore: false, nodes: ["legacy"], edges: [], lines: { rust: [5, 9], typescript: [5, 7], python: [4, 6] } },
      { title: I18N_KEYS.PATTERNS_ADAPTER_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_ADAPTER_STEP_4_TEXT, showBefore: false, nodes: ["adapter", "iface", "legacy"], edges: ["is", "wraps"], lines: { rust: [11, 17], typescript: [9, 12], python: [8, 12] } },
      { title: I18N_KEYS.PATTERNS_ADAPTER_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_ADAPTER_STEP_5_TEXT, showBefore: false, nodes: ["client", "iface", "adapter", "legacy"], edges: ["calls", "is", "wraps"], lines: { rust: [1, 17], typescript: [1, 12], python: [1, 12] } },
    ],
    code: {
      rust: { before: "fn run(printer: &LegacyPrinter) {\n    printer.print_text(\"started\");\n}", after: "pub trait Logger {\n    fn log(&self, msg: &str);\n}\n\npub struct LegacyPrinter;\n\nimpl LegacyPrinter {\n    pub fn print_text(&self, text: &str) { println!(\"{text}\"); }\n}\n\npub struct PrinterAdapter {\n    inner: LegacyPrinter,\n}\n\nimpl Logger for PrinterAdapter {\n    fn log(&self, msg: &str) { self.inner.print_text(msg); }\n}" },
      typescript: { before: "function run(printer: LegacyPrinter): void {\n  printer.printText(\"started\");\n}", after: "interface Logger {\n  log(msg: string): void;\n}\n\nclass LegacyPrinter {\n  printText(text: string): void { console.log(text); }\n}\n\nclass PrinterAdapter implements Logger {\n  constructor(private inner: LegacyPrinter) {}\n  log(msg: string): void { this.inner.printText(msg); }\n}" },
      python: { before: "def run(printer):\n    printer.print_text(\"started\")", after: "class Logger(Protocol):\n    def log(self, msg: str) -> None: ...\n\nclass LegacyPrinter:\n    def print_text(self, text: str) -> None:\n        print(text)\n\nclass PrinterAdapter:\n    def __init__(self, inner: LegacyPrinter) -> None:\n        self._inner = inner\n    def log(self, msg: str) -> None:\n        self._inner.print_text(msg)" },
    },
    tryout: {
      event: "log(started)",
      parts: [
        { id: "adapter", name: "PrinterAdapter", on: true, log: "log(started) becomes print_text(started)", note: I18N_KEYS.PATTERNS_ADAPTER_PART_ADAPTER },
        { id: "prefix", name: "Prefix", on: false, log: "adds [log] before the text", note: I18N_KEYS.PATTERNS_ADAPTER_PART_PREFIX },
        { id: "legacy", name: "LegacyPrinter", on: true, log: "prints: started", note: I18N_KEYS.PATTERNS_ADAPTER_PART_LEGACY },
      ],
    },
  },
  {
    id: "builder",
    category: "creation",
    title: I18N_KEYS.PATTERNS_BUILDER_TITLE,
    summary: I18N_KEYS.PATTERNS_BUILDER_SUMMARY,
    when: I18N_KEYS.PATTERNS_BUILDER_WHEN,
    whenNot: I18N_KEYS.PATTERNS_BUILDER_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 42, y: 26, w: 76, title: "Caller", sub: "send()", dashed: true },
        { id: "builder", x: 236, y: 26, w: 138, title: "RequestBuilder", sub: "url, method, build()", dashed: false },
        { id: "product", x: 486, y: 26, w: 78, title: "Request", sub: "built once", dashed: false },
      ],
      edges: [
        { id: "calls", path: "M118 46H234", label: { x: 182, y: 38, key: I18N_KEYS.PATTERNS_BUILDER_EDGE_CALLS } },
        { id: "builds", path: "M374 46H484", label: { x: 426, y: 38, key: I18N_KEYS.PATTERNS_BUILDER_EDGE_BUILDS } },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_BUILDER_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_BUILDER_STEP_1_TEXT, showBefore: true, nodes: ["client"], edges: [], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_BUILDER_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_BUILDER_STEP_2_TEXT, showBefore: false, nodes: ["product"], edges: [], lines: { rust: [1, 4], typescript: [1, 3], python: [1, 4] } },
      { title: I18N_KEYS.PATTERNS_BUILDER_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_BUILDER_STEP_3_TEXT, showBefore: false, nodes: ["builder", "product"], edges: ["builds"], lines: { rust: [6, 22], typescript: [5, 15], python: [6, 14] } },
      { title: I18N_KEYS.PATTERNS_BUILDER_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_BUILDER_STEP_4_TEXT, showBefore: false, nodes: ["client", "builder", "product"], edges: ["calls", "builds"], lines: { rust: [24, 26], typescript: [17, 19], python: [16, 17] } },
      { title: I18N_KEYS.PATTERNS_BUILDER_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_BUILDER_STEP_5_TEXT, showBefore: false, nodes: ["client", "builder", "product"], edges: ["calls", "builds"], lines: { rust: [1, 26], typescript: [1, 19], python: [1, 17] } },
    ],
    code: {
      rust: { before: "fn send() {\n    let r = Request::new(\"https://example.test\", \"GET\", None, 30, false);\n}", after: "pub struct Request {\n    url: String,\n    method: String,\n}\n\npub struct RequestBuilder {\n    url: String,\n    method: String,\n}\n\nimpl RequestBuilder {\n    pub fn new(url: &str) -> Self {\n        Self { url: url.to_string(), method: \"GET\".to_string() }\n    }\n    pub fn method(mut self, method: &str) -> Self {\n        self.method = method.to_string();\n        self\n    }\n    pub fn build(self) -> Request {\n        Request { url: self.url, method: self.method }\n    }\n}\n\npub fn send() -> Request {\n    RequestBuilder::new(\"https://example.test\").method(\"POST\").build()\n}" },
      typescript: { before: "function send(): Request {\n  return new Request(\"https://example.test\", \"GET\", undefined, 30, false);\n}", after: "class Request {\n  constructor(readonly url: string, readonly method: string) {}\n}\n\nclass RequestBuilder {\n  private method = \"GET\";\n  constructor(private url: string) {}\n  withMethod(method: string): this {\n    this.method = method;\n    return this;\n  }\n  build(): Request {\n    return new Request(this.url, this.method);\n  }\n}\n\nfunction send(): Request {\n  return new RequestBuilder(\"https://example.test\").withMethod(\"POST\").build();\n}" },
      python: { before: "def send():\n    return Request(\"https://example.test\", \"GET\", None, 30, False)", after: "class Request:\n    def __init__(self, url: str, method: str) -> None:\n        self.url = url\n        self.method = method\n\nclass RequestBuilder:\n    def __init__(self, url: str) -> None:\n        self._url = url\n        self._method = \"GET\"\n    def with_method(self, method: str) -> \"RequestBuilder\":\n        self._method = method\n        return self\n    def build(self) -> Request:\n        return Request(self._url, self._method)\n\ndef send() -> Request:\n    return RequestBuilder(\"https://example.test\").with_method(\"POST\").build()" },
    },
    tryout: {
      event: "send()",
      parts: [
        { id: "url", name: "URL", on: true, log: "url = https://example.test", note: I18N_KEYS.PATTERNS_BUILDER_PART_URL },
        { id: "method", name: "Method POST", on: true, log: "method = POST", note: I18N_KEYS.PATTERNS_BUILDER_PART_METHOD },
        { id: "retry", name: "Retries", on: false, log: "retries = 3", note: I18N_KEYS.PATTERNS_BUILDER_PART_RETRY },
      ],
    },
  },
  {
    id: "command",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_COMMAND_TITLE,
    summary: I18N_KEYS.PATTERNS_COMMAND_SUMMARY,
    when: I18N_KEYS.PATTERNS_COMMAND_WHEN,
    whenNot: I18N_KEYS.PATTERNS_COMMAND_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "button", x: 67, y: 26, w: 76, title: "Button", sub: "press()", dashed: true },
        { id: "iface", x: 417, y: 26, w: 76, title: "Command", sub: "execute()", dashed: false },
        { id: "save", x: 272, y: 166, w: 96, title: "SaveCommand", sub: "execute", dashed: false },
        { id: "del", x: 430, y: 166, w: 110, title: "DeleteCommand", sub: "execute", dashed: false },
      ],
      edges: [
        { id: "holds", path: "M143 46H415", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_COMMAND_EDGE_HOLDS } },
        { id: "is1", path: "M320 166L423 68", label: null },
        { id: "is2", path: "M485 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_COMMAND_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_COMMAND_STEP_1_TEXT, showBefore: true, nodes: ["button"], edges: [], lines: { rust: [1, 7], typescript: [1, 4], python: [1, 5] } },
      { title: I18N_KEYS.PATTERNS_COMMAND_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_COMMAND_STEP_2_TEXT, showBefore: false, nodes: ["iface", "button"], edges: ["holds"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_COMMAND_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_COMMAND_STEP_3_TEXT, showBefore: false, nodes: ["save", "del", "iface"], edges: ["is1", "is2"], lines: { rust: [5, 15], typescript: [5, 11], python: [4, 10] } },
      { title: I18N_KEYS.PATTERNS_COMMAND_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_COMMAND_STEP_4_TEXT, showBefore: false, nodes: ["button", "iface"], edges: ["holds"], lines: { rust: [17, 23], typescript: [13, 16], python: [12, 16] } },
      { title: I18N_KEYS.PATTERNS_COMMAND_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_COMMAND_STEP_5_TEXT, showBefore: false, nodes: ["button", "iface", "save", "del"], edges: ["holds", "is1", "is2"], lines: { rust: [1, 23], typescript: [1, 16], python: [1, 16] } },
    ],
    code: {
      rust: { before: "fn on_press(kind: &str) {\n    match kind {\n        \"save\" => save(),\n        \"delete\" => delete(),\n        _ => {}\n    }\n}", after: "pub trait Command {\n    fn execute(&self);\n}\n\npub struct SaveCommand;\n\nimpl Command for SaveCommand {\n    fn execute(&self) { println!(\"saved\"); }\n}\n\npub struct DeleteCommand;\n\nimpl Command for DeleteCommand {\n    fn execute(&self) { println!(\"deleted\"); }\n}\n\npub struct Button {\n    command: Box<dyn Command>,\n}\n\nimpl Button {\n    pub fn press(&self) { self.command.execute(); }\n}" },
      typescript: { before: "function onPress(kind: string): void {\n  if (kind === \"save\") save();\n  else if (kind === \"delete\") remove();\n}", after: "interface Command {\n  execute(): void;\n}\n\nclass SaveCommand implements Command {\n  execute(): void { console.log(\"saved\"); }\n}\n\nclass DeleteCommand implements Command {\n  execute(): void { console.log(\"deleted\"); }\n}\n\nclass Button {\n  constructor(private command: Command) {}\n  press(): void { this.command.execute(); }\n}" },
      python: { before: "def on_press(kind):\n    if kind == \"save\":\n        save()\n    elif kind == \"delete\":\n        delete()", after: "class Command(Protocol):\n    def execute(self) -> None: ...\n\nclass SaveCommand:\n    def execute(self) -> None:\n        print(\"saved\")\n\nclass DeleteCommand:\n    def execute(self) -> None:\n        print(\"deleted\")\n\nclass Button:\n    def __init__(self, command: Command) -> None:\n        self._command = command\n    def press(self) -> None:\n        self._command.execute()" },
    },
    tryout: {
      event: "press()",
      parts: [
        { id: "save", name: "SaveCommand", on: true, log: "saved", note: I18N_KEYS.PATTERNS_COMMAND_PART_SAVE },
        { id: "delete", name: "DeleteCommand", on: false, log: "deleted", note: I18N_KEYS.PATTERNS_COMMAND_PART_DELETE },
        { id: "undo", name: "Undo", on: false, log: "undo: takes the last command back", note: I18N_KEYS.PATTERNS_COMMAND_PART_UNDO },
      ],
    },
  },
  {
    id: "composite",
    category: "structure",
    title: I18N_KEYS.PATTERNS_COMPOSITE_TITLE,
    summary: I18N_KEYS.PATTERNS_COMPOSITE_SUMMARY,
    when: I18N_KEYS.PATTERNS_COMPOSITE_WHEN,
    whenNot: I18N_KEYS.PATTERNS_COMPOSITE_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 52, y: 26, w: 76, title: "Caller", sub: "size()", dashed: true },
        { id: "iface", x: 247, y: 26, w: 76, title: "Node", sub: "size()", dashed: false },
        { id: "file", x: 247, y: 166, w: 76, title: "File", sub: "size", dashed: false },
        { id: "folder", x: 425, y: 26, w: 120, title: "Folder", sub: "sums its children", dashed: false },
      ],
      edges: [
        { id: "calls", path: "M128 46H245", label: null },
        { id: "isleaf", path: "M285 166V68", label: null },
        { id: "isgroup", path: "M425 46H325", label: null },
        { id: "holds", path: "M485 66V186H325", label: { x: 490, y: 130, key: I18N_KEYS.PATTERNS_COMPOSITE_EDGE_HOLDS } },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_COMPOSITE_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_COMPOSITE_STEP_1_TEXT, showBefore: true, nodes: ["client", "file", "folder"], edges: [], lines: { rust: [1, 6], typescript: [1, 4], python: [1, 4] } },
      { title: I18N_KEYS.PATTERNS_COMPOSITE_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_COMPOSITE_STEP_2_TEXT, showBefore: false, nodes: ["iface", "client"], edges: ["calls"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_COMPOSITE_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_COMPOSITE_STEP_3_TEXT, showBefore: false, nodes: ["file", "iface"], edges: ["isleaf"], lines: { rust: [5, 11], typescript: [5, 8], python: [4, 8] } },
      { title: I18N_KEYS.PATTERNS_COMPOSITE_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_COMPOSITE_STEP_4_TEXT, showBefore: false, nodes: ["folder", "iface", "file"], edges: ["isgroup", "holds"], lines: { rust: [13, 19], typescript: [10, 13], python: [10, 14] } },
      { title: I18N_KEYS.PATTERNS_COMPOSITE_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_COMPOSITE_STEP_5_TEXT, showBefore: false, nodes: ["client", "iface", "file", "folder"], edges: ["calls", "isleaf", "isgroup", "holds"], lines: { rust: [1, 19], typescript: [1, 13], python: [1, 14] } },
    ],
    code: {
      rust: { before: "fn total(item: &Item) -> u64 {\n    match item {\n        Item::File(bytes) => *bytes,\n        Item::Folder(items) => items.iter().map(total).sum(),\n    }\n}", after: "pub trait Node {\n    fn size(&self) -> u64;\n}\n\npub struct File {\n    bytes: u64,\n}\n\nimpl Node for File {\n    fn size(&self) -> u64 { self.bytes }\n}\n\npub struct Folder {\n    children: Vec<Box<dyn Node>>,\n}\n\nimpl Node for Folder {\n    fn size(&self) -> u64 { self.children.iter().map(|c| c.size()).sum() }\n}" },
      typescript: { before: "function total(item: File | Folder): number {\n  if (item instanceof File) return item.bytes;\n  return item.items.reduce((sum, i) => sum + total(i), 0);\n}", after: "interface Node {\n  size(): number;\n}\n\nclass File implements Node {\n  constructor(private bytes: number) {}\n  size(): number { return this.bytes; }\n}\n\nclass Folder implements Node {\n  constructor(private children: Node[]) {}\n  size(): number { return this.children.reduce((sum, c) => sum + c.size(), 0); }\n}" },
      python: { before: "def total(item):\n    if isinstance(item, File):\n        return item.nbytes\n    return sum(total(i) for i in item.items)", after: "class Node(Protocol):\n    def size(self) -> int: ...\n\nclass File:\n    def __init__(self, nbytes: int) -> None:\n        self._nbytes = nbytes\n    def size(self) -> int:\n        return self._nbytes\n\nclass Folder:\n    def __init__(self, children: list[Node]) -> None:\n        self._children = children\n    def size(self) -> int:\n        return sum(c.size() for c in self._children)" },
    },
    tryout: {
      event: "size(folder)",
      parts: [
        { id: "file", name: "File a", on: true, log: "file a: 10", note: I18N_KEYS.PATTERNS_COMPOSITE_PART_FILE },
        { id: "sub", name: "Subfolder b", on: true, log: "folder b: 20 (two files)", note: I18N_KEYS.PATTERNS_COMPOSITE_PART_SUB },
        { id: "big", name: "File c", on: false, log: "file c: 70", note: I18N_KEYS.PATTERNS_COMPOSITE_PART_BIG },
      ],
    },
  },
  {
    id: "decorator",
    category: "structure",
    title: I18N_KEYS.PATTERNS_DECORATOR_TITLE,
    summary: I18N_KEYS.PATTERNS_DECORATOR_SUMMARY,
    when: I18N_KEYS.PATTERNS_DECORATOR_WHEN,
    whenNot: I18N_KEYS.PATTERNS_DECORATOR_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "caller", x: 52, y: 26, w: 76, title: "Caller", sub: "send(msg)", dashed: true },
        { id: "iface", x: 247, y: 26, w: 76, title: "Notifier", sub: "send(msg)", dashed: false },
        { id: "logging", x: 423, y: 26, w: 114, title: "Logging", sub: "wraps a Notifier", dashed: false },
        { id: "email", x: 247, y: 166, w: 76, title: "Email", sub: "send", dashed: false },
      ],
      edges: [
        { id: "calls", path: "M128 46H245", label: null },
        { id: "wraps", path: "M423 46H325", label: { x: 384, y: 38, key: I18N_KEYS.PATTERNS_DECORATOR_EDGE_WRAPS } },
        { id: "inner", path: "M480 66V186H325", label: null },
        { id: "is", path: "M285 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_DECORATOR_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_DECORATOR_STEP_1_TEXT, showBefore: true, nodes: ["caller"], edges: [], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 3] } },
      { title: I18N_KEYS.PATTERNS_DECORATOR_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_DECORATOR_STEP_2_TEXT, showBefore: false, nodes: ["iface", "caller"], edges: ["calls"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_DECORATOR_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_DECORATOR_STEP_3_TEXT, showBefore: false, nodes: ["email", "iface"], edges: ["is"], lines: { rust: [5, 9], typescript: [5, 7], python: [5, 7] } },
      { title: I18N_KEYS.PATTERNS_DECORATOR_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_DECORATOR_STEP_4_TEXT, showBefore: false, nodes: ["logging", "iface", "email"], edges: ["wraps", "inner"], lines: { rust: [11, 20], typescript: [9, 16], python: [10, 16] } },
      { title: I18N_KEYS.PATTERNS_DECORATOR_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_DECORATOR_STEP_5_TEXT, showBefore: false, nodes: ["iface", "logging", "email"], edges: ["wraps", "inner", "is"], lines: { rust: [1, 20], typescript: [1, 16], python: [1, 16] } },
    ],
    code: {
      rust: { before: "fn send(msg: &str, log: bool, retry: bool) {\n    // every wish is one more flag\n}", after: "pub trait Notifier {\n    fn send(&self, msg: &str);\n}\n\npub struct Email;\n\nimpl Notifier for Email {\n    fn send(&self, msg: &str) { println!(\"mail: {msg}\"); }\n}\n\npub struct Logging<N: Notifier> {\n    inner: N,\n}\n\nimpl<N: Notifier> Notifier for Logging<N> {\n    fn send(&self, msg: &str) {\n        println!(\"log: {msg}\");\n        self.inner.send(msg);\n    }\n}" },
      typescript: { before: "function send(msg: string, log: boolean, retry: boolean): void {\n  // every wish is one more flag\n}", after: "interface Notifier {\n  send(msg: string): void;\n}\n\nclass Email implements Notifier {\n  send(msg: string): void { console.log(`mail: ${msg}`); }\n}\n\nclass Logging implements Notifier {\n  constructor(private inner: Notifier) {}\n\n  send(msg: string): void {\n    console.log(`log: ${msg}`);\n    this.inner.send(msg);\n  }\n}" },
      python: { before: "def send(msg, log=False, retry=False):\n    # every wish is one more flag\n    ...", after: "class Notifier(Protocol):\n    def send(self, msg: str) -> None: ...\n\n\nclass Email:\n    def send(self, msg: str) -> None:\n        print(f\"mail: {msg}\")\n\n\nclass Logging:\n    def __init__(self, inner: Notifier) -> None:\n        self._inner = inner\n\n    def send(self, msg: str) -> None:\n        print(f\"log: {msg}\")\n        self._inner.send(msg)" },
    },
    tryout: {
      event: "send(hello)",
      parts: [
        { id: "logging", name: "Logging", on: true, log: "log: hello", note: I18N_KEYS.PATTERNS_DECORATOR_PART_LOGGING },
        { id: "retry", name: "Retry", on: false, log: "retry: sends again when it fails", note: I18N_KEYS.PATTERNS_DECORATOR_PART_RETRY },
        { id: "email", name: "Email", on: true, log: "mail: hello", note: I18N_KEYS.PATTERNS_DECORATOR_PART_EMAIL },
      ],
    },
  },
  {
    id: "facade",
    category: "structure",
    title: I18N_KEYS.PATTERNS_FACADE_TITLE,
    summary: I18N_KEYS.PATTERNS_FACADE_SUMMARY,
    when: I18N_KEYS.PATTERNS_FACADE_WHEN,
    whenNot: I18N_KEYS.PATTERNS_FACADE_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 47, y: 96, w: 76, title: "Caller", sub: "run", dashed: true },
        { id: "facade", x: 227, y: 96, w: 96, title: "VideoFacade", sub: "watch(file)", dashed: false },
        { id: "decoder", x: 457, y: 26, w: 76, title: "Decoder", sub: "decode", dashed: false },
        { id: "player", x: 457, y: 166, w: 76, title: "Player", sub: "play", dashed: false },
      ],
      edges: [
        { id: "calls", path: "M123 116H225", label: null },
        { id: "d", path: "M323 100L455 46", label: null },
        { id: "p", path: "M323 132L455 186", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_FACADE_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_FACADE_STEP_1_TEXT, showBefore: true, nodes: ["client", "decoder", "player"], edges: [], lines: { rust: [1, 4], typescript: [1, 4], python: [1, 3] } },
      { title: I18N_KEYS.PATTERNS_FACADE_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_FACADE_STEP_2_TEXT, showBefore: false, nodes: ["decoder", "player"], edges: [], lines: { rust: [1, 11], typescript: [1, 7], python: [1, 7] } },
      { title: I18N_KEYS.PATTERNS_FACADE_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_FACADE_STEP_3_TEXT, showBefore: false, nodes: ["facade", "decoder", "player"], edges: ["d", "p"], lines: { rust: [13, 23], typescript: [9, 12], python: [9, 14] } },
      { title: I18N_KEYS.PATTERNS_FACADE_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_FACADE_STEP_4_TEXT, showBefore: false, nodes: ["client", "facade"], edges: ["calls"], lines: { rust: [25, 27], typescript: [14, 16], python: [16, 17] } },
      { title: I18N_KEYS.PATTERNS_FACADE_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_FACADE_STEP_5_TEXT, showBefore: false, nodes: ["client", "facade", "decoder", "player"], edges: ["calls", "d", "p"], lines: { rust: [1, 27], typescript: [1, 16], python: [1, 17] } },
    ],
    code: {
      rust: { before: "fn watch(file: &str) {\n    let data = Decoder.decode(file);\n    Player.play(&data);\n}", after: "pub struct Decoder;\n\nimpl Decoder {\n    pub fn decode(&self, file: &str) -> Vec<u8> { file.as_bytes().to_vec() }\n}\n\npub struct Player;\n\nimpl Player {\n    pub fn play(&self, data: &[u8]) { println!(\"{} bytes\", data.len()); }\n}\n\npub struct VideoFacade {\n    decoder: Decoder,\n    player: Player,\n}\n\nimpl VideoFacade {\n    pub fn watch(&self, file: &str) {\n        let data = self.decoder.decode(file);\n        self.player.play(&data);\n    }\n}\n\npub fn run(video: &VideoFacade) {\n    video.watch(\"film.mp4\");\n}" },
      typescript: { before: "function watch(file: string): void {\n  const data = new Decoder().decode(file);\n  new Player().play(data);\n}", after: "class Decoder {\n  decode(file: string): string { return file; }\n}\n\nclass Player {\n  play(data: string): void { console.log(data); }\n}\n\nclass VideoFacade {\n  constructor(private decoder: Decoder, private player: Player) {}\n  watch(file: string): void { this.player.play(this.decoder.decode(file)); }\n}\n\nfunction run(video: VideoFacade): void {\n  video.watch(\"film.mp4\");\n}" },
      python: { before: "def watch(file):\n    data = Decoder().decode(file)\n    Player().play(data)", after: "class Decoder:\n    def decode(self, file: str) -> str:\n        return file\n\nclass Player:\n    def play(self, data: str) -> None:\n        print(data)\n\nclass VideoFacade:\n    def __init__(self, decoder: Decoder, player: Player) -> None:\n        self._decoder = decoder\n        self._player = player\n    def watch(self, file: str) -> None:\n        self._player.play(self._decoder.decode(file))\n\ndef run(video: VideoFacade) -> None:\n    video.watch(\"film.mp4\")" },
    },
    tryout: {
      event: "watch(film.mp4)",
      parts: [
        { id: "decoder", name: "Decoder", on: true, log: "decoded film.mp4", note: I18N_KEYS.PATTERNS_FACADE_PART_DECODER },
        { id: "player", name: "Player", on: true, log: "playing the data", note: I18N_KEYS.PATTERNS_FACADE_PART_PLAYER },
        { id: "subtitles", name: "Subtitles", on: false, log: "loads the subtitle file", note: I18N_KEYS.PATTERNS_FACADE_PART_SUBTITLES },
      ],
    },
  },
  {
    id: "factory-method",
    category: "creation",
    title: I18N_KEYS.PATTERNS_FACTORY_METHOD_TITLE,
    summary: I18N_KEYS.PATTERNS_FACTORY_METHOD_SUMMARY,
    when: I18N_KEYS.PATTERNS_FACTORY_METHOD_WHEN,
    whenNot: I18N_KEYS.PATTERNS_FACTORY_METHOD_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "caller", x: 45, y: 26, w: 120, title: "Caller", sub: "asks for a report", dashed: true },
        { id: "factory", x: 395, y: 26, w: 120, title: "make_report", sub: "chooses the class", dashed: false },
        { id: "iface", x: 242, y: 166, w: 76, title: "Report", sub: "render()", dashed: false },
        { id: "csv", x: 49, y: 166, w: 82, title: "CsvReport", sub: "render", dashed: false },
        { id: "pdf", x: 439, y: 166, w: 82, title: "PdfReport", sub: "render", dashed: false },
      ],
      edges: [
        { id: "asks", path: "M165 46H393", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_FACTORY_METHOD_EDGE_ASKS } },
        { id: "returns", path: "M455 66V120H280V164", label: { x: 368, y: 112, key: I18N_KEYS.PATTERNS_FACTORY_METHOD_EDGE_RETURNS } },
        { id: "csv", path: "M131 186H240", label: null },
        { id: "pdf", path: "M439 186H320", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_1_TEXT, showBefore: true, nodes: ["caller"], edges: [], lines: { rust: [1, 7], typescript: [1, 4], python: [1, 4] } },
      { title: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_2_TEXT, showBefore: false, nodes: ["iface"], edges: ["returns"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_3_TEXT, showBefore: false, nodes: ["csv", "pdf", "iface"], edges: ["csv", "pdf"], lines: { rust: [5, 14], typescript: [5, 11], python: [5, 12] } },
      { title: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_4_TEXT, showBefore: false, nodes: ["caller", "factory", "iface"], edges: ["asks", "returns"], lines: { rust: [15, 20], typescript: [12, 15], python: [15, 18] } },
      { title: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_FACTORY_METHOD_STEP_5_TEXT, showBefore: false, nodes: ["factory"], edges: ["asks"], lines: { rust: [1, 20], typescript: [1, 15], python: [1, 18] } },
    ],
    code: {
      rust: { before: "fn export(kind: Kind) -> String {\n    if kind == Kind::Pdf {\n        PdfReport.render()\n    } else {\n        CsvReport.render()\n    }\n}", after: "pub trait Report {\n    fn render(&self) -> String;\n}\n\npub struct CsvReport;\npub struct PdfReport;\n\nimpl Report for CsvReport {\n    fn render(&self) -> String { \"a;b\".to_string() }\n}\nimpl Report for PdfReport {\n    fn render(&self) -> String { \"%PDF\".to_string() }\n}\n\npub fn make_report(kind: Kind) -> Box<dyn Report> {\n    match kind {\n        Kind::Csv => Box::new(CsvReport),\n        Kind::Pdf => Box::new(PdfReport),\n    }\n}" },
      typescript: { before: "function exportReport(kind: Kind): string {\n  if (kind === \"pdf\") return new PdfReport().render();\n  return new CsvReport().render();\n}", after: "interface Report {\n  render(): string;\n}\n\nclass CsvReport implements Report {\n  render(): string { return \"a;b\"; }\n}\nclass PdfReport implements Report {\n  render(): string { return \"%PDF\"; }\n}\n\nfunction makeReport(kind: Kind): Report {\n  if (kind === \"pdf\") return new PdfReport();\n  return new CsvReport();\n}" },
      python: { before: "def export_report(kind):\n    if kind == \"pdf\":\n        return PdfReport().render()\n    return CsvReport().render()", after: "class Report(Protocol):\n    def render(self) -> str: ...\n\n\nclass CsvReport:\n    def render(self) -> str:\n        return \"a;b\"\n\n\nclass PdfReport:\n    def render(self) -> str:\n        return \"%PDF\"\n\n\ndef make_report(kind: Kind) -> Report:\n    if kind == Kind.PDF:\n        return PdfReport()\n    return CsvReport()" },
    },
    tryout: {
      event: "make_report(kind)",
      parts: [
        { id: "csv", name: "CsvReport", on: true, log: "Kind csv gives CsvReport: a;b", note: I18N_KEYS.PATTERNS_FACTORY_METHOD_PART_CSV },
        { id: "pdf", name: "PdfReport", on: true, log: "Kind pdf gives PdfReport: %PDF", note: I18N_KEYS.PATTERNS_FACTORY_METHOD_PART_PDF },
      ],
    },
  },
  {
    id: "iterator",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_ITERATOR_TITLE,
    summary: I18N_KEYS.PATTERNS_ITERATOR_SUMMARY,
    when: I18N_KEYS.PATTERNS_ITERATOR_WHEN,
    whenNot: I18N_KEYS.PATTERNS_ITERATOR_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 41, y: 26, w: 108, title: "Caller", sub: "walks the songs", dashed: true },
        { id: "iface", x: 403, y: 26, w: 104, title: "SongIterator", sub: "next_song()", dashed: false },
        { id: "list", x: 268, y: 166, w: 104, title: "ListIterator", sub: "in order", dashed: false },
        { id: "shuffle", x: 422, y: 166, w: 126, title: "ShuffleIterator", sub: "random order", dashed: true },
      ],
      edges: [
        { id: "uses", path: "M149 46H401", label: null },
        { id: "is1", path: "M320 166L409 68", label: null },
        { id: "is2", path: "M485 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_ITERATOR_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_ITERATOR_STEP_1_TEXT, showBefore: true, nodes: ["client"], edges: [], lines: { rust: [1, 5], typescript: [1, 5], python: [1, 3] } },
      { title: I18N_KEYS.PATTERNS_ITERATOR_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_ITERATOR_STEP_2_TEXT, showBefore: false, nodes: ["iface"], edges: [], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_ITERATOR_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_ITERATOR_STEP_3_TEXT, showBefore: false, nodes: ["list", "iface"], edges: ["is1"], lines: { rust: [5, 16], typescript: [5, 9], python: [4, 12] } },
      { title: I18N_KEYS.PATTERNS_ITERATOR_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_ITERATOR_STEP_4_TEXT, showBefore: false, nodes: ["client", "iface"], edges: ["uses"], lines: { rust: [18, 22], typescript: [11, 15], python: [14, 16] } },
      { title: I18N_KEYS.PATTERNS_ITERATOR_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_ITERATOR_STEP_5_TEXT, showBefore: false, nodes: ["client", "iface", "list", "shuffle"], edges: ["uses", "is1", "is2"], lines: { rust: [1, 22], typescript: [1, 15], python: [1, 16] } },
    ],
    code: {
      rust: { before: "fn play_all(songs: &Vec<String>) {\n    for i in 0..songs.len() {\n        println!(\"{}\", songs[i]);\n    }\n}", after: "pub trait SongIterator {\n    fn next_song(&mut self) -> Option<String>;\n}\n\npub struct ListIterator {\n    songs: Vec<String>,\n    at: usize,\n}\n\nimpl SongIterator for ListIterator {\n    fn next_song(&mut self) -> Option<String> {\n        let song = self.songs.get(self.at).cloned();\n        self.at += 1;\n        song\n    }\n}\n\npub fn play_all(it: &mut dyn SongIterator) {\n    while let Some(song) = it.next_song() {\n        println!(\"{song}\");\n    }\n}" },
      typescript: { before: "function playAll(songs: string[]): void {\n  for (let i = 0; i < songs.length; i++) {\n    console.log(songs[i]);\n  }\n}", after: "interface SongIterator {\n  next(): string | undefined;\n}\n\nclass ListIterator implements SongIterator {\n  private at = 0;\n  constructor(private songs: string[]) {}\n  next(): string | undefined { return this.songs[this.at++]; }\n}\n\nfunction playAll(it: SongIterator): void {\n  for (let song = it.next(); song !== undefined; song = it.next()) {\n    console.log(song);\n  }\n}" },
      python: { before: "def play_all(songs):\n    for i in range(len(songs)):\n        print(songs[i])", after: "class SongIterator(Protocol):\n    def next(self) -> str | None: ...\n\nclass ListIterator:\n    def __init__(self, songs: list[str]) -> None:\n        self._songs = songs\n        self._at = 0\n    def next(self) -> str | None:\n        if self._at >= len(self._songs):\n            return None\n        self._at += 1\n        return self._songs[self._at - 1]\n\ndef play_all(it: SongIterator) -> None:\n    while (song := it.next()) is not None:\n        print(song)" },
    },
    tryout: {
      event: "play_all()",
      parts: [
        { id: "list", name: "ListIterator", on: true, log: "song 1, song 2, song 3", note: I18N_KEYS.PATTERNS_ITERATOR_PART_LIST },
        { id: "shuffle", name: "ShuffleIterator", on: false, log: "song 3, song 1, song 2", note: I18N_KEYS.PATTERNS_ITERATOR_PART_SHUFFLE },
        { id: "end", name: "Stop at the end", on: true, log: "next gives nothing: done", note: I18N_KEYS.PATTERNS_ITERATOR_PART_END },
      ],
    },
  },
  {
    id: "observer",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_OBSERVER_TITLE,
    summary: I18N_KEYS.PATTERNS_OBSERVER_SUMMARY,
    when: I18N_KEYS.PATTERNS_OBSERVER_WHEN,
    whenNot: I18N_KEYS.PATTERNS_OBSERVER_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "bus", x: 42, y: 26, w: 126, title: "EventBus", sub: "subscribe, publish", dashed: false },
        { id: "iface", x: 407, y: 26, w: 96, title: "Observer", sub: "update(event)", dashed: false },
        { id: "mail", x: 268, y: 166, w: 104, title: "MailObserver", sub: "update", dashed: false },
        { id: "stock", x: 425, y: 166, w: 110, title: "StockObserver", sub: "update", dashed: false },
        { id: "order", x: 58, y: 166, w: 114, title: "Order", sub: "raises the event", dashed: true },
      ],
      edges: [
        { id: "holds", path: "M168 46H405", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_OBSERVER_EDGE_HOLDS } },
        { id: "mail", path: "M320 166V120H455V68", label: null },
        { id: "stock", path: "M480 166V68", label: null },
        { id: "raises", path: "M105 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_OBSERVER_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_OBSERVER_STEP_1_TEXT, showBefore: true, nodes: ["order", "mail", "stock"], edges: [], lines: { rust: [1, 4], typescript: [1, 4], python: [1, 3] } },
      { title: I18N_KEYS.PATTERNS_OBSERVER_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_OBSERVER_STEP_2_TEXT, showBefore: false, nodes: ["iface"], edges: ["holds"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_OBSERVER_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_OBSERVER_STEP_3_TEXT, showBefore: false, nodes: ["bus", "iface"], edges: ["holds"], lines: { rust: [5, 12], typescript: [5, 10], python: [5, 10] } },
      { title: I18N_KEYS.PATTERNS_OBSERVER_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_OBSERVER_STEP_4_TEXT, showBefore: false, nodes: ["order", "bus", "mail", "stock"], edges: ["raises", "mail", "stock"], lines: { rust: [13, 15], typescript: [11, 13], python: [12, 13] } },
      { title: I18N_KEYS.PATTERNS_OBSERVER_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_OBSERVER_STEP_5_TEXT, showBefore: false, nodes: ["bus"], edges: [], lines: { rust: [5, 16], typescript: [5, 14], python: [5, 13] } },
    ],
    code: {
      rust: { before: "fn place_order(order: &Order) {\n    send_mail(order);\n    book_stock(order);\n}", after: "pub trait Observer {\n    fn update(&self, event: &OrderEvent);\n}\n\npub struct EventBus {\n    observers: Vec<Box<dyn Observer>>,\n}\n\nimpl EventBus {\n    pub fn subscribe(&mut self, o: Box<dyn Observer>) {\n        self.observers.push(o);\n    }\n    pub fn publish(&self, e: &OrderEvent) {\n        for o in &self.observers { o.update(e); }\n    }\n}" },
      typescript: { before: "function placeOrder(order: Order): void {\n  sendMail(order);\n  bookStock(order);\n}", after: "interface Observer {\n  update(event: OrderEvent): void;\n}\n\nclass EventBus {\n  private observers: Observer[] = [];\n\n  subscribe(o: Observer): void {\n    this.observers.push(o);\n  }\n  publish(e: OrderEvent): void {\n    for (const o of this.observers) o.update(e);\n  }\n}" },
      python: { before: "def place_order(order):\n    send_mail(order)\n    book_stock(order)", after: "class Observer(Protocol):\n    def update(self, event: OrderEvent) -> None: ...\n\n\nclass EventBus:\n    def __init__(self) -> None:\n        self._observers: list[Observer] = []\n\n    def subscribe(self, o: Observer) -> None:\n        self._observers.append(o)\n\n    def publish(self, e: OrderEvent) -> None:\n        for o in self._observers: o.update(e)" },
    },
    tryout: {
      event: "OrderPlaced #4711",
      parts: [
        { id: "mail", name: "MailObserver", on: true, log: "Mail to customer@example.test", note: I18N_KEYS.PATTERNS_OBSERVER_PART_MAIL },
        { id: "stock", name: "StockObserver", on: true, log: "Stock minus 1", note: I18N_KEYS.PATTERNS_OBSERVER_PART_STOCK },
        { id: "audit", name: "AuditObserver", on: false, log: "Entry in the audit log", note: I18N_KEYS.PATTERNS_OBSERVER_PART_AUDIT },
      ],
    },
  },
  {
    id: "prototype",
    category: "creation",
    title: I18N_KEYS.PATTERNS_PROTOTYPE_TITLE,
    summary: I18N_KEYS.PATTERNS_PROTOTYPE_SUMMARY,
    when: I18N_KEYS.PATTERNS_PROTOTYPE_WHEN,
    whenNot: I18N_KEYS.PATTERNS_PROTOTYPE_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 52, y: 26, w: 76, title: "Caller", sub: "duplicate", dashed: true },
        { id: "iface", x: 252, y: 26, w: 76, title: "Shape", sub: "clone()", dashed: false },
        { id: "circle", x: 457, y: 26, w: 76, title: "Circle", sub: "clone", dashed: false },
        { id: "copy", x: 440, y: 166, w: 110, title: "Circle (copy)", sub: "a new object", dashed: false },
      ],
      edges: [
        { id: "asks", path: "M128 46H250", label: null },
        { id: "is", path: "M457 46H330", label: null },
        { id: "makes", path: "M495 66V164", label: { x: 500, y: 118, key: I18N_KEYS.PATTERNS_PROTOTYPE_EDGE_MAKES } },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_1_TEXT, showBefore: true, nodes: ["client"], edges: [], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_2_TEXT, showBefore: false, nodes: ["iface", "client"], edges: ["asks"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_3_TEXT, showBefore: false, nodes: ["circle", "iface"], edges: ["is"], lines: { rust: [5, 12], typescript: [5, 8], python: [4, 8] } },
      { title: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_4_TEXT, showBefore: false, nodes: ["client", "iface", "circle", "copy"], edges: ["asks", "makes"], lines: { rust: [14, 16], typescript: [10, 12], python: [10, 11] } },
      { title: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_PROTOTYPE_STEP_5_TEXT, showBefore: false, nodes: ["client", "iface", "circle", "copy"], edges: ["asks", "is", "makes"], lines: { rust: [1, 16], typescript: [1, 12], python: [1, 11] } },
    ],
    code: {
      rust: { before: "fn duplicate(c: &Circle) -> Circle {\n    Circle { radius: c.radius, color: c.color.clone() }\n}", after: "pub trait Shape {\n    fn clone_box(&self) -> Box<dyn Shape>;\n}\n\n#[derive(Clone)]\npub struct Circle {\n    pub radius: f64,\n}\n\nimpl Shape for Circle {\n    fn clone_box(&self) -> Box<dyn Shape> { Box::new(self.clone()) }\n}\n\npub fn duplicate(shape: &dyn Shape) -> Box<dyn Shape> {\n    shape.clone_box()\n}" },
      typescript: { before: "function duplicate(c: Circle): Circle {\n  return new Circle(c.radius, c.color);\n}", after: "interface Shape {\n  clone(): Shape;\n}\n\nclass Circle implements Shape {\n  constructor(public radius: number) {}\n  clone(): Shape { return new Circle(this.radius); }\n}\n\nfunction duplicate(shape: Shape): Shape {\n  return shape.clone();\n}" },
      python: { before: "def duplicate(c):\n    return Circle(c.radius, c.color)", after: "class Shape(Protocol):\n    def clone(self) -> \"Shape\": ...\n\nclass Circle:\n    def __init__(self, radius: float) -> None:\n        self.radius = radius\n    def clone(self) -> \"Circle\":\n        return copy.copy(self)\n\ndef duplicate(shape: Shape) -> Shape:\n    return shape.clone()" },
    },
    tryout: {
      event: "duplicate(circle)",
      parts: [
        { id: "circle", name: "Circle", on: true, log: "copy of the circle, radius 4", note: I18N_KEYS.PATTERNS_PROTOTYPE_PART_CIRCLE },
        { id: "deep", name: "Deep copy", on: false, log: "copies the nested list, too", note: I18N_KEYS.PATTERNS_PROTOTYPE_PART_DEEP },
        { id: "registry", name: "Registry of originals", on: false, log: "hands out a copy by name", note: I18N_KEYS.PATTERNS_PROTOTYPE_PART_REGISTRY },
      ],
    },
  },
  {
    id: "proxy",
    category: "structure",
    title: I18N_KEYS.PATTERNS_PROXY_TITLE,
    summary: I18N_KEYS.PATTERNS_PROXY_SUMMARY,
    when: I18N_KEYS.PATTERNS_PROXY_WHEN,
    whenNot: I18N_KEYS.PATTERNS_PROXY_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 52, y: 26, w: 76, title: "Caller", sub: "show()", dashed: true },
        { id: "iface", x: 247, y: 26, w: 76, title: "Image", sub: "show()", dashed: false },
        { id: "proxy", x: 419, y: 26, w: 132, title: "LazyImage", sub: "loads on first show", dashed: false },
        { id: "real", x: 216, y: 166, w: 138, title: "RealImage", sub: "show, loads the file", dashed: false },
      ],
      edges: [
        { id: "calls", path: "M128 46H245", label: null },
        { id: "stands", path: "M419 46H325", label: null },
        { id: "inner", path: "M485 66V186H356", label: null },
        { id: "is", path: "M285 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_PROXY_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_PROXY_STEP_1_TEXT, showBefore: true, nodes: ["client", "real"], edges: [], lines: { rust: [1, 4], typescript: [1, 4], python: [1, 3] } },
      { title: I18N_KEYS.PATTERNS_PROXY_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_PROXY_STEP_2_TEXT, showBefore: false, nodes: ["iface", "client"], edges: ["calls"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_PROXY_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_PROXY_STEP_3_TEXT, showBefore: false, nodes: ["real", "iface"], edges: ["is"], lines: { rust: [5, 11], typescript: [5, 8], python: [4, 8] } },
      { title: I18N_KEYS.PATTERNS_PROXY_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_PROXY_STEP_4_TEXT, showBefore: false, nodes: ["proxy", "iface", "real"], edges: ["stands", "inner"], lines: { rust: [13, 23], typescript: [10, 17], python: [10, 17] } },
      { title: I18N_KEYS.PATTERNS_PROXY_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_PROXY_STEP_5_TEXT, showBefore: false, nodes: ["client", "iface", "proxy", "real"], edges: ["calls", "stands", "inner", "is"], lines: { rust: [1, 23], typescript: [1, 17], python: [1, 17] } },
    ],
    code: {
      rust: { before: "fn open(path: &str) {\n    let mut image = RealImage { path: path.to_string() };\n    image.show();\n}", after: "pub trait Image {\n    fn show(&mut self);\n}\n\npub struct RealImage {\n    path: String,\n}\n\nimpl Image for RealImage {\n    fn show(&mut self) { println!(\"showing {}\", self.path); }\n}\n\npub struct LazyImage {\n    path: String,\n    real: Option<RealImage>,\n}\n\nimpl Image for LazyImage {\n    fn show(&mut self) {\n        let path = self.path.clone();\n        self.real.get_or_insert_with(|| RealImage { path }).show();\n    }\n}" },
      typescript: { before: "function open(path: string): void {\n  const image = new RealImage(path);\n  image.show();\n}", after: "interface Image {\n  show(): void;\n}\n\nclass RealImage implements Image {\n  constructor(private path: string) {}\n  show(): void { console.log(`showing ${this.path}`); }\n}\n\nclass LazyImage implements Image {\n  private real?: RealImage;\n  constructor(private path: string) {}\n  show(): void {\n    this.real ??= new RealImage(this.path);\n    this.real.show();\n  }\n}" },
      python: { before: "def open_image(path):\n    image = RealImage(path)\n    image.show()", after: "class Image(Protocol):\n    def show(self) -> None: ...\n\nclass RealImage:\n    def __init__(self, path: str) -> None:\n        self._path = path\n    def show(self) -> None:\n        print(f\"showing {self._path}\")\n\nclass LazyImage:\n    def __init__(self, path: str) -> None:\n        self._path = path\n        self._real = None\n    def show(self) -> None:\n        if self._real is None:\n            self._real = RealImage(self._path)\n        self._real.show()" },
    },
    tryout: {
      event: "show(photo.png)",
      parts: [
        { id: "lazy", name: "LazyImage", on: true, log: "waits until show is called", note: I18N_KEYS.PATTERNS_PROXY_PART_LAZY },
        { id: "load", name: "Load on first show", on: true, log: "loads photo.png", note: I18N_KEYS.PATTERNS_PROXY_PART_LOAD },
        { id: "real", name: "RealImage", on: true, log: "showing photo.png", note: I18N_KEYS.PATTERNS_PROXY_PART_REAL },
      ],
    },
  },
  {
    id: "repository",
    category: "structure",
    title: I18N_KEYS.PATTERNS_REPOSITORY_TITLE,
    summary: I18N_KEYS.PATTERNS_REPOSITORY_SUMMARY,
    when: I18N_KEYS.PATTERNS_REPOSITORY_WHEN,
    whenNot: I18N_KEYS.PATTERNS_REPOSITORY_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "shop", x: 60, y: 26, w: 90, title: "Shop", sub: "place(order)", dashed: false },
        { id: "repo", x: 410, y: 26, w: 110, title: "OrderRepository", sub: "find, save", dashed: false },
        { id: "mem", x: 282, y: 166, w: 96, title: "MemoryOrders", sub: "find, save", dashed: false },
        { id: "file", x: 442, y: 166, w: 96, title: "FileOrders", sub: "find, save", dashed: false },
        { id: "caller", x: 58, y: 166, w: 114, title: "Caller", sub: "chooses the store", dashed: true },
      ],
      edges: [
        { id: "uses", path: "M150 46H408", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_REPOSITORY_EDGE_USES } },
        { id: "mem", path: "M320 166V120H455V68", label: null },
        { id: "file", path: "M480 166V68", label: null },
        { id: "picks", path: "M105 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_REPOSITORY_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_REPOSITORY_STEP_1_TEXT, showBefore: true, nodes: ["shop"], edges: [], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_REPOSITORY_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_REPOSITORY_STEP_2_TEXT, showBefore: false, nodes: ["repo"], edges: ["uses"], lines: { rust: [1, 4], typescript: [1, 4], python: [1, 3] } },
      { title: I18N_KEYS.PATTERNS_REPOSITORY_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_REPOSITORY_STEP_3_TEXT, showBefore: false, nodes: ["mem", "file", "repo"], edges: ["mem", "file"], lines: { rust: [6, 12], typescript: [6, 10], python: [6, 14] } },
      { title: I18N_KEYS.PATTERNS_REPOSITORY_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_REPOSITORY_STEP_4_TEXT, showBefore: false, nodes: ["caller", "shop", "repo"], edges: ["picks", "uses"], lines: { rust: [14, 20], typescript: [12, 15], python: [17, 22] } },
      { title: I18N_KEYS.PATTERNS_REPOSITORY_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_REPOSITORY_STEP_5_TEXT, showBefore: false, nodes: ["shop", "repo"], edges: ["uses"], lines: { rust: [1, 20], typescript: [1, 15], python: [1, 22] } },
    ],
    code: {
      rust: { before: "fn place(items: &mut HashMap<u32, String>, id: u32, order: String) {\n    items.insert(id, order);\n}", after: "pub trait OrderRepository {\n    fn find(&self, id: u32) -> Option<String>;\n    fn save(&mut self, id: u32, order: String);\n}\n\n#[derive(Default)]\npub struct MemoryOrders { items: HashMap<u32, String> }\n\nimpl OrderRepository for MemoryOrders {\n    fn find(&self, id: u32) -> Option<String> { self.items.get(&id).cloned() }\n    fn save(&mut self, id: u32, order: String) { self.items.insert(id, order); }\n}\n\npub struct Shop<R: OrderRepository> {\n    orders: R,\n}\n\nimpl<R: OrderRepository> Shop<R> {\n    pub fn place(&mut self, id: u32, order: String) { self.orders.save(id, order); }\n}" },
      typescript: { before: "function place(items: Map<number, string>, id: number, order: string): void {\n  items.set(id, order);\n}", after: "interface OrderRepository {\n  find(id: number): string | undefined;\n  save(id: number, order: string): void;\n}\n\nclass MemoryOrders implements OrderRepository {\n  private items = new Map<number, string>();\n  find(id: number): string | undefined { return this.items.get(id); }\n  save(id: number, order: string): void { this.items.set(id, order); }\n}\n\nclass Shop {\n  constructor(private orders: OrderRepository) {}\n  place(id: number, order: string): void { this.orders.save(id, order); }\n}" },
      python: { before: "def place(items, id, order):\n    items[id] = order", after: "class OrderRepository(Protocol):\n    def find(self, id: int) -> str | None: ...\n    def save(self, id: int, order: str) -> None: ...\n\n\nclass MemoryOrders:\n    def __init__(self) -> None:\n        self._items: dict[int, str] = {}\n\n    def find(self, id: int) -> str | None:\n        return self._items.get(id)\n\n    def save(self, id: int, order: str) -> None:\n        self._items[id] = order\n\n\nclass Shop:\n    def __init__(self, orders: OrderRepository) -> None:\n        self._orders = orders\n\n    def place(self, id: int, order: str) -> None:\n        self._orders.save(id, order)" },
    },
    tryout: {
      event: "place(order 7)",
      parts: [
        { id: "mem", name: "MemoryOrders", on: true, log: "MemoryOrders: order 7 kept in memory", note: I18N_KEYS.PATTERNS_REPOSITORY_PART_MEM },
        { id: "file", name: "FileOrders", on: false, log: "FileOrders: order 7 written to orders.json", note: I18N_KEYS.PATTERNS_REPOSITORY_PART_FILE },
      ],
    },
  },
  {
    id: "singleton",
    category: "creation",
    title: I18N_KEYS.PATTERNS_SINGLETON_TITLE,
    summary: I18N_KEYS.PATTERNS_SINGLETON_SUMMARY,
    when: I18N_KEYS.PATTERNS_SINGLETON_WHEN,
    whenNot: I18N_KEYS.PATTERNS_SINGLETON_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "a", x: 33, y: 26, w: 114, title: "Caller A", sub: "needs the config", dashed: true },
        { id: "b", x: 33, y: 166, w: 114, title: "Caller B", sub: "needs the config", dashed: true },
        { id: "get", x: 251, y: 96, w: 108, title: "Config.get", sub: "the only way in", dashed: false },
        { id: "inst", x: 445, y: 96, w: 90, title: "Config", sub: "one instance", dashed: false },
      ],
      edges: [
        { id: "a", path: "M147 46L249 100", label: null },
        { id: "b", path: "M147 186L249 130", label: null },
        { id: "holds", path: "M359 116H443", label: { x: 404, y: 106, key: I18N_KEYS.PATTERNS_SINGLETON_EDGE_HOLDS } },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_SINGLETON_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_SINGLETON_STEP_1_TEXT, showBefore: true, nodes: ["a", "b"], edges: [], lines: { rust: [1, 4], typescript: [1, 4], python: [1, 3] } },
      { title: I18N_KEYS.PATTERNS_SINGLETON_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_SINGLETON_STEP_2_TEXT, showBefore: false, nodes: ["inst"], edges: [], lines: { rust: [3, 7], typescript: [1, 4], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_SINGLETON_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_SINGLETON_STEP_3_TEXT, showBefore: false, nodes: ["get", "inst"], edges: ["holds"], lines: { rust: [9, 11], typescript: [6, 8], python: [4, 8] } },
      { title: I18N_KEYS.PATTERNS_SINGLETON_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_SINGLETON_STEP_4_TEXT, showBefore: false, nodes: ["a", "b", "get"], edges: ["a", "b"], lines: { rust: [9, 11], typescript: [6, 8], python: [4, 8] } },
      { title: I18N_KEYS.PATTERNS_SINGLETON_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_SINGLETON_STEP_5_TEXT, showBefore: false, nodes: ["get", "inst"], edges: ["holds"], lines: { rust: [1, 11], typescript: [1, 10], python: [1, 8] } },
    ],
    code: {
      rust: { before: "fn start() {\n    let a = Config::load();\n    let b = Config::load();\n}", after: "use std::sync::OnceLock;\n\npub struct Config {\n    pub name: String,\n}\n\nstatic CONFIG: OnceLock<Config> = OnceLock::new();\n\npub fn config() -> &'static Config {\n    CONFIG.get_or_init(|| Config { name: \"demo\".to_string() })\n}" },
      typescript: { before: "function start(): void {\n  const a = new Config();\n  const b = new Config();\n}", after: "class Config {\n  private static instance: Config | null = null;\n\n  private constructor(readonly name: string) {}\n\n  static get(): Config {\n    Config.instance ??= new Config(\"demo\");\n    return Config.instance;\n  }\n}" },
      python: { before: "def start():\n    a = Config()\n    b = Config()", after: "class Config:\n    _instance = None\n\n    def __new__(cls):\n        if cls._instance is None:\n            cls._instance = super().__new__(cls)\n            cls._instance.name = \"demo\"\n        return cls._instance" },
    },
    tryout: {
      event: "Config.get()",
      parts: [
        { id: "a", name: "Caller A", on: true, log: "Caller A gets instance 1", note: I18N_KEYS.PATTERNS_SINGLETON_PART_A },
        { id: "b", name: "Caller B", on: true, log: "Caller B gets instance 1", note: I18N_KEYS.PATTERNS_SINGLETON_PART_B },
        { id: "c", name: "Caller C", on: false, log: "Caller C gets instance 1", note: I18N_KEYS.PATTERNS_SINGLETON_PART_C },
      ],
    },
  },
  {
    id: "state",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_STATE_TITLE,
    summary: I18N_KEYS.PATTERNS_STATE_SUMMARY,
    when: I18N_KEYS.PATTERNS_STATE_WHEN,
    whenNot: I18N_KEYS.PATTERNS_STATE_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "player", x: 67, y: 26, w: 76, title: "Player", sub: "press()", dashed: true },
        { id: "iface", x: 417, y: 26, w: 76, title: "State", sub: "press()", dashed: false },
        { id: "playing", x: 266, y: 166, w: 108, title: "Playing", sub: "press -> Paused", dashed: false },
        { id: "paused", x: 428, y: 166, w: 114, title: "Paused", sub: "press -> Playing", dashed: false },
      ],
      edges: [
        { id: "holds", path: "M143 46H415", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_STATE_EDGE_HOLDS } },
        { id: "is1", path: "M320 166L423 68", label: null },
        { id: "is2", path: "M485 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_STATE_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_STATE_STEP_1_TEXT, showBefore: true, nodes: ["player"], edges: [], lines: { rust: [1, 3], typescript: [1, 5], python: [1, 5] } },
      { title: I18N_KEYS.PATTERNS_STATE_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_STATE_STEP_2_TEXT, showBefore: false, nodes: ["iface", "player"], edges: ["holds"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_STATE_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_STATE_STEP_3_TEXT, showBefore: false, nodes: ["playing", "paused", "iface"], edges: ["is1", "is2"], lines: { rust: [5, 15], typescript: [5, 11], python: [4, 10] } },
      { title: I18N_KEYS.PATTERNS_STATE_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_STATE_STEP_4_TEXT, showBefore: false, nodes: ["player", "iface"], edges: ["holds"], lines: { rust: [17, 23], typescript: [13, 16], python: [12, 16] } },
      { title: I18N_KEYS.PATTERNS_STATE_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_STATE_STEP_5_TEXT, showBefore: false, nodes: ["player", "iface", "playing", "paused"], edges: ["holds", "is1", "is2"], lines: { rust: [1, 23], typescript: [1, 16], python: [1, 16] } },
    ],
    code: {
      rust: { before: "fn press(playing: &mut bool) {\n    if *playing { *playing = false; } else { *playing = true; }\n}", after: "pub trait State {\n    fn press(&self) -> Box<dyn State>;\n}\n\npub struct Playing;\n\nimpl State for Playing {\n    fn press(&self) -> Box<dyn State> { Box::new(Paused) }\n}\n\npub struct Paused;\n\nimpl State for Paused {\n    fn press(&self) -> Box<dyn State> { Box::new(Playing) }\n}\n\npub struct Player {\n    state: Box<dyn State>,\n}\n\nimpl Player {\n    pub fn press(&mut self) { self.state = self.state.press(); }\n}" },
      typescript: { before: "let playing = false;\n\nfunction press(): void {\n  playing = !playing;\n}", after: "interface State {\n  press(): State;\n}\n\nclass Playing implements State {\n  press(): State { return new Paused(); }\n}\n\nclass Paused implements State {\n  press(): State { return new Playing(); }\n}\n\nclass Player {\n  constructor(private state: State) {}\n  press(): void { this.state = this.state.press(); }\n}" },
      python: { before: "def press(player):\n    if player.playing:\n        player.playing = False\n    else:\n        player.playing = True", after: "class State(Protocol):\n    def press(self) -> \"State\": ...\n\nclass Playing:\n    def press(self) -> State:\n        return Paused()\n\nclass Paused:\n    def press(self) -> State:\n        return Playing()\n\nclass Player:\n    def __init__(self, state: State) -> None:\n        self._state = state\n    def press(self) -> None:\n        self._state = self._state.press()" },
    },
    tryout: {
      event: "press()",
      parts: [
        { id: "playing", name: "Playing", on: true, log: "playing: press goes to paused", note: I18N_KEYS.PATTERNS_STATE_PART_PLAYING },
        { id: "paused", name: "Paused", on: true, log: "paused: press goes to playing", note: I18N_KEYS.PATTERNS_STATE_PART_PAUSED },
        { id: "stopped", name: "Stopped", on: false, log: "stopped: press does nothing", note: I18N_KEYS.PATTERNS_STATE_PART_STOPPED },
      ],
    },
  },
  {
    id: "strategy",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_STRATEGY_TITLE,
    summary: I18N_KEYS.PATTERNS_STRATEGY_SUMMARY,
    when: I18N_KEYS.PATTERNS_STRATEGY_WHEN,
    whenNot: I18N_KEYS.PATTERNS_STRATEGY_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "ctx", x: 60, y: 26, w: 90, title: "Checkout", sub: "price(order)", dashed: false },
        { id: "iface", x: 410, y: 26, w: 90, title: "PriceRule", sub: "apply(total)", dashed: false },
        { id: "flat", x: 282, y: 166, w: 76, title: "FlatRate", sub: "apply", dashed: false },
        { id: "sale", x: 442, y: 166, w: 76, title: "SaleRate", sub: "apply", dashed: false },
        { id: "caller", x: 58, y: 166, w: 114, title: "Caller", sub: "chooses the rule", dashed: true },
      ],
      edges: [
        { id: "uses", path: "M150 46H408", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_STRATEGY_EDGE_USES } },
        { id: "flat", path: "M320 166V120H455V68", label: null },
        { id: "sale", path: "M480 166V68", label: null },
        { id: "picks", path: "M105 166V68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_STRATEGY_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_STRATEGY_STEP_1_TEXT, showBefore: true, nodes: ["ctx"], edges: [], lines: { rust: [1, 6], typescript: [1, 4], python: [1, 4] } },
      { title: I18N_KEYS.PATTERNS_STRATEGY_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_STRATEGY_STEP_2_TEXT, showBefore: false, nodes: ["iface"], edges: ["uses"], lines: { rust: [1, 3], typescript: [1, 3], python: [1, 2] } },
      { title: I18N_KEYS.PATTERNS_STRATEGY_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_STRATEGY_STEP_3_TEXT, showBefore: false, nodes: ["flat", "sale", "iface"], edges: ["flat", "sale"], lines: { rust: [5, 13], typescript: [5, 10], python: [5, 12] } },
      { title: I18N_KEYS.PATTERNS_STRATEGY_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_STRATEGY_STEP_4_TEXT, showBefore: false, nodes: ["caller", "ctx", "iface"], edges: ["picks", "uses"], lines: { rust: [15, 22], typescript: [12, 18], python: [15, 20] } },
      { title: I18N_KEYS.PATTERNS_STRATEGY_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_STRATEGY_STEP_5_TEXT, showBefore: false, nodes: ["ctx", "iface"], edges: ["uses"], lines: { rust: [1, 22], typescript: [1, 18], python: [1, 20] } },
    ],
    code: {
      rust: { before: "fn price(total: u64, kind: &str) -> u64 {\n    match kind {\n        \"sale\" => total * 80 / 100,\n        _ => total,\n    }\n}", after: "pub trait PriceRule {\n    fn apply(&self, total: u64) -> u64;\n}\n\npub struct FlatRate;\npub struct SaleRate;\n\nimpl PriceRule for FlatRate {\n    fn apply(&self, total: u64) -> u64 { total }\n}\nimpl PriceRule for SaleRate {\n    fn apply(&self, total: u64) -> u64 { total * 80 / 100 }\n}\n\npub struct Checkout {\n    rule: Box<dyn PriceRule>,\n}\n\nimpl Checkout {\n    pub fn new(rule: Box<dyn PriceRule>) -> Self { Self { rule } }\n    pub fn price(&self, total: u64) -> u64 { self.rule.apply(total) }\n}" },
      typescript: { before: "function price(total: number, kind: string): number {\n  if (kind === \"sale\") return (total * 80) / 100;\n  return total;\n}", after: "interface PriceRule {\n  apply(total: number): number;\n}\n\nclass FlatRate implements PriceRule {\n  apply(total: number): number { return total; }\n}\nclass SaleRate implements PriceRule {\n  apply(total: number): number { return (total * 80) / 100; }\n}\n\nclass Checkout {\n  constructor(private rule: PriceRule) {}\n\n  price(total: number): number {\n    return this.rule.apply(total);\n  }\n}" },
      python: { before: "def price(total, kind):\n    if kind == \"sale\":\n        return total * 80 // 100\n    return total", after: "class PriceRule(Protocol):\n    def apply(self, total: int) -> int: ...\n\n\nclass FlatRate:\n    def apply(self, total: int) -> int:\n        return total\n\n\nclass SaleRate:\n    def apply(self, total: int) -> int:\n        return total * 80 // 100\n\n\nclass Checkout:\n    def __init__(self, rule: PriceRule) -> None:\n        self._rule = rule\n\n    def price(self, total: int) -> int:\n        return self._rule.apply(total)" },
    },
    tryout: {
      event: "Total 100",
      parts: [
        { id: "flat", name: "FlatRate", on: true, log: "FlatRate: 100", note: I18N_KEYS.PATTERNS_STRATEGY_PART_FLAT },
        { id: "sale", name: "SaleRate", on: false, log: "SaleRate: 80", note: I18N_KEYS.PATTERNS_STRATEGY_PART_SALE },
      ],
    },
  },
  {
    id: "template-method",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_TITLE,
    summary: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_SUMMARY,
    when: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_WHEN,
    whenNot: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "client", x: 47, y: 26, w: 76, title: "Caller", sub: "render()", dashed: true },
        { id: "base", x: 223, y: 26, w: 144, title: "Report", sub: "render(): fixed order", dashed: false },
        { id: "sales", x: 222, y: 166, w: 96, title: "SalesReport", sub: "body()", dashed: false },
        { id: "stock", x: 437, y: 166, w: 96, title: "StockReport", sub: "body()", dashed: true },
      ],
      edges: [
        { id: "calls", path: "M123 46H221", label: null },
        { id: "is1", path: "M270 166V68", label: null },
        { id: "is2", path: "M470 166L360 68", label: null },
      ],
    },
    steps: [
      { title: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_1_TITLE, text: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_1_TEXT, showBefore: true, nodes: ["client"], edges: [], lines: { rust: [1, 5], typescript: [1, 5], python: [1, 4] } },
      { title: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_2_TITLE, text: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_2_TEXT, showBefore: false, nodes: ["base"], edges: [], lines: { rust: [1, 6], typescript: [1, 6], python: [1, 5] } },
      { title: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_3_TITLE, text: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_3_TEXT, showBefore: false, nodes: ["sales", "base"], edges: ["is1"], lines: { rust: [8, 12], typescript: [8, 10], python: [7, 9] } },
      { title: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_4_TITLE, text: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_4_TEXT, showBefore: false, nodes: ["client", "base"], edges: ["calls"], lines: { rust: [14, 16], typescript: [12, 14], python: [11, 12] } },
      { title: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_5_TITLE, text: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_STEP_5_TEXT, showBefore: false, nodes: ["client", "base", "sales", "stock"], edges: ["calls", "is1", "is2"], lines: { rust: [1, 16], typescript: [1, 14], python: [1, 12] } },
    ],
    code: {
      rust: { before: "fn print_sales() {\n    println!(\"header\");\n    println!(\"sales: 42\");\n    println!(\"footer\");\n}", after: "pub trait Report {\n    fn body(&self) -> String;\n    fn render(&self) -> String {\n        format!(\"header\\n{}\\nfooter\", self.body())\n    }\n}\n\npub struct SalesReport;\n\nimpl Report for SalesReport {\n    fn body(&self) -> String { \"sales: 42\".to_string() }\n}\n\npub fn print(report: &dyn Report) {\n    println!(\"{}\", report.render());\n}" },
      typescript: { before: "function printSales(): void {\n  console.log(\"header\");\n  console.log(\"sales: 42\");\n  console.log(\"footer\");\n}", after: "abstract class Report {\n  abstract body(): string;\n  render(): string {\n    return `header\\n${this.body()}\\nfooter`;\n  }\n}\n\nclass SalesReport extends Report {\n  body(): string { return \"sales: 42\"; }\n}\n\nfunction print(report: Report): void {\n  console.log(report.render());\n}" },
      python: { before: "def print_sales():\n    print(\"header\")\n    print(\"sales: 42\")\n    print(\"footer\")", after: "class Report(ABC):\n    @abstractmethod\n    def body(self) -> str: ...\n    def render(self) -> str:\n        return f\"header\\n{self.body()}\\nfooter\"\n\nclass SalesReport(Report):\n    def body(self) -> str:\n        return \"sales: 42\"\n\ndef print_report(report: Report) -> None:\n    print(report.render())" },
    },
    tryout: {
      event: "render()",
      parts: [
        { id: "header", name: "Header", on: true, log: "header", note: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_PART_HEADER },
        { id: "sales", name: "SalesReport body", on: true, log: "sales: 42", note: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_PART_SALES },
        { id: "stock", name: "StockReport body", on: false, log: "stock: 7", note: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_PART_STOCK },
        { id: "footer", name: "Footer", on: true, log: "footer", note: I18N_KEYS.PATTERNS_TEMPLATE_METHOD_PART_FOOTER },
      ],
    },
  },
];
