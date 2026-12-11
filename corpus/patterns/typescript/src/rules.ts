export interface PriceRule { apply(total: number): number }

export class FlatRate implements PriceRule {
  apply(total: number): number { return total; }
}
export class SaleRate implements PriceRule {
  apply(total: number): number { return (total * 80) / 100; }
}
export class BulkRate implements PriceRule {
  apply(total: number): number { return (total * 90) / 100; }
}

export class Checkout {
  constructor(private rule: PriceRule) {}
  price(total: number): number { return this.rule.apply(total); }
}

const REGISTRY: Record<string, () => PriceRule> = {
  flat: () => new FlatRate(),
  sale: () => new SaleRate(),
  bulk: () => new BulkRate(),
};

export class PriceRuleFactory {
  create(kind: string): PriceRule { return REGISTRY[kind](); }
}

export function createRule(kind: string): PriceRule { return REGISTRY[kind](); }

export class LoggedRate implements PriceRule {
  constructor(private inner: PriceRule) {}
  apply(total: number): number { return this.inner.apply(total); }
}
