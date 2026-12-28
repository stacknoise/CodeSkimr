package demo;

class Reader {
    void open() {}
}

class Writer {
    void open() {}
}

class Store {
    Reader reader() { return null; }
}

class Cell<V> {
    V get() { return null; }
}

class Use {
    void chain(Store store) {
        store.reader().open();
    }

    void inferred(Store store) {
        var held = store.reader();
        held.open();
    }

    <T> void unknown(Cell<Reader> cell) {
        cell.get().open();
    }
}
