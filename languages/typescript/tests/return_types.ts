class Reader {
  open(): void {}
}

class Writer {
  open(): void {}
}

class Store {
  reader(): Reader {
    return new Reader();
  }
}

class Cell<V> {
  get(): V {
    return null as unknown as V;
  }
}

class Builder {
  open(): void {}
  step(): this {
    return this;
  }
}

class Loose {
  make(): any {
    return null;
  }
}

class Use {
  chain(store: Store): void {
    store.reader().open();
  }

  unknown(cell: Cell<Reader>): void {
    cell.get().open();
  }

  fluent(builder: Builder): void {
    builder.step().open();
  }

  loose(source: Loose): void {
    source.make().open();
  }
}
