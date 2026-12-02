// Generated from patterns/*.toml by tools/codegen. Do not edit.

import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Lesson } from "./types";

/** The lessons of the page, in the order of the list. */
export const LESSONS: readonly Lesson[] = [
  {
    id: "decorator",
    category: "structure",
    title: I18N_KEYS.PATTERNS_DECORATOR_TITLE,
    summary: I18N_KEYS.PATTERNS_DECORATOR_SUMMARY,
    when: I18N_KEYS.PATTERNS_DECORATOR_WHEN,
    whenNot: I18N_KEYS.PATTERNS_DECORATOR_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "caller", x: 20, y: 20, w: 140, title: "Caller", sub: "send(msg)", dashed: true },
        { id: "iface", x: 215, y: 20, w: 140, title: "Notifier", sub: "send(msg)", dashed: false },
        { id: "logging", x: 410, y: 20, w: 140, title: "Logging", sub: "wraps a Notifier", dashed: false },
        { id: "email", x: 215, y: 160, w: 140, title: "Email", sub: "send", dashed: false },
      ],
      edges: [
        { id: "calls", path: "M160 46H213", label: null },
        { id: "wraps", path: "M410 46H357", label: { x: 384, y: 38, key: I18N_KEYS.PATTERNS_DECORATOR_EDGE_WRAPS } },
        { id: "inner", path: "M480 72V186H357", label: null },
        { id: "is", path: "M285 160V74", label: null },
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
    id: "factory-method",
    category: "creation",
    title: I18N_KEYS.PATTERNS_FACTORY_METHOD_TITLE,
    summary: I18N_KEYS.PATTERNS_FACTORY_METHOD_SUMMARY,
    when: I18N_KEYS.PATTERNS_FACTORY_METHOD_WHEN,
    whenNot: I18N_KEYS.PATTERNS_FACTORY_METHOD_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "caller", x: 20, y: 20, w: 170, title: "Caller", sub: "asks for a report", dashed: true },
        { id: "factory", x: 370, y: 20, w: 170, title: "make_report", sub: "chooses the class", dashed: false },
        { id: "iface", x: 195, y: 160, w: 170, title: "Report", sub: "render()", dashed: false },
        { id: "csv", x: 20, y: 160, w: 140, title: "CsvReport", sub: "render", dashed: false },
        { id: "pdf", x: 410, y: 160, w: 140, title: "PdfReport", sub: "render", dashed: false },
      ],
      edges: [
        { id: "asks", path: "M190 46H368", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_FACTORY_METHOD_EDGE_ASKS } },
        { id: "returns", path: "M455 72V120H280V158", label: { x: 368, y: 112, key: I18N_KEYS.PATTERNS_FACTORY_METHOD_EDGE_RETURNS } },
        { id: "csv", path: "M90 160V130H195V186", label: null },
        { id: "pdf", path: "M410 186H367", label: null },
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
    id: "observer",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_OBSERVER_TITLE,
    summary: I18N_KEYS.PATTERNS_OBSERVER_SUMMARY,
    when: I18N_KEYS.PATTERNS_OBSERVER_WHEN,
    whenNot: I18N_KEYS.PATTERNS_OBSERVER_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "bus", x: 20, y: 20, w: 170, title: "EventBus", sub: "subscribe, publish", dashed: false },
        { id: "iface", x: 370, y: 20, w: 170, title: "Observer", sub: "update(event)", dashed: false },
        { id: "mail", x: 250, y: 160, w: 140, title: "MailObserver", sub: "update", dashed: false },
        { id: "stock", x: 410, y: 160, w: 140, title: "StockObserver", sub: "update", dashed: false },
        { id: "order", x: 20, y: 160, w: 190, title: "Order", sub: "raises the event", dashed: true },
      ],
      edges: [
        { id: "holds", path: "M190 46H368", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_OBSERVER_EDGE_HOLDS } },
        { id: "mail", path: "M320 160V120H455V74", label: null },
        { id: "stock", path: "M480 160V74", label: null },
        { id: "raises", path: "M105 160V74", label: null },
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
    id: "singleton",
    category: "creation",
    title: I18N_KEYS.PATTERNS_SINGLETON_TITLE,
    summary: I18N_KEYS.PATTERNS_SINGLETON_SUMMARY,
    when: I18N_KEYS.PATTERNS_SINGLETON_WHEN,
    whenNot: I18N_KEYS.PATTERNS_SINGLETON_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "a", x: 20, y: 20, w: 140, title: "Caller A", sub: "needs the config", dashed: true },
        { id: "b", x: 20, y: 160, w: 140, title: "Caller B", sub: "needs the config", dashed: true },
        { id: "get", x: 230, y: 90, w: 150, title: "Config.get", sub: "the only way in", dashed: false },
        { id: "inst", x: 430, y: 90, w: 120, title: "Config", sub: "one instance", dashed: false },
      ],
      edges: [
        { id: "a", path: "M160 46L228 100", label: null },
        { id: "b", path: "M160 186L228 130", label: null },
        { id: "holds", path: "M380 116H428", label: { x: 404, y: 106, key: I18N_KEYS.PATTERNS_SINGLETON_EDGE_HOLDS } },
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
    id: "strategy",
    category: "behavior",
    title: I18N_KEYS.PATTERNS_STRATEGY_TITLE,
    summary: I18N_KEYS.PATTERNS_STRATEGY_SUMMARY,
    when: I18N_KEYS.PATTERNS_STRATEGY_WHEN,
    whenNot: I18N_KEYS.PATTERNS_STRATEGY_WHEN_NOT,
    diagram: {
      nodes: [
        { id: "ctx", x: 20, y: 20, w: 170, title: "Checkout", sub: "price(order)", dashed: false },
        { id: "iface", x: 370, y: 20, w: 170, title: "PriceRule", sub: "apply(total)", dashed: false },
        { id: "flat", x: 250, y: 160, w: 140, title: "FlatRate", sub: "apply", dashed: false },
        { id: "sale", x: 410, y: 160, w: 140, title: "SaleRate", sub: "apply", dashed: false },
        { id: "caller", x: 20, y: 160, w: 190, title: "Caller", sub: "chooses the rule", dashed: true },
      ],
      edges: [
        { id: "uses", path: "M190 46H368", label: { x: 279, y: 38, key: I18N_KEYS.PATTERNS_STRATEGY_EDGE_USES } },
        { id: "flat", path: "M320 160V120H455V74", label: null },
        { id: "sale", path: "M480 160V74", label: null },
        { id: "picks", path: "M105 160V74", label: null },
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
];
