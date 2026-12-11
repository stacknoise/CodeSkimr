const SALES = "s";
const STOCK = "t";

export class Report {
  render() {
    return this.header() + this.body();
  }
  header() {
    return "";
  }
  body() {
    return "";
  }
}

export class SalesReport extends Report {
  body() {
    return SALES;
  }
}

export class StockReport extends Report {
  body() {
    return STOCK;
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
