package demo.b;

import demo.a.Store;

/** The implementation in another package, which imports the contract by name. */
public class MemoryStore implements Store {
    /** Saves one text. */
    @Override
    public void save(String text) {}
}
