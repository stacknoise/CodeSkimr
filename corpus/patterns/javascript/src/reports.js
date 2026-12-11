export class Report {
  render() {
    return this.header() + this.body();
  }
  header() {
    return "h";
  }
  body() {
    return "";
  }
}

export class SalesReport extends Report {
  body() {
    return "sales";
  }
}

export class StockReport extends Report {
  body() {
    return "stock";
  }
}

export class Settings {
  static instance() {
    return Settings.shared;
  }
  #secret = 1;
  constructor() {
    this.value = this.#secret;
  }
}
