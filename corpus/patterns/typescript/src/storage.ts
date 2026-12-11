export interface ItemRepository {
  get(key: string): string;
  save(key: string, value: string): void;
}

export class MemoryItemStore implements ItemRepository {
  private items = new Map<string, string>();
  get(key: string): string { return this.items.get(key) ?? ""; }
  save(key: string, value: string): void { this.items.set(key, value); }
}

export class FileItemStore implements ItemRepository {
  get(key: string): string { return key; }
  save(key: string, value: string): void { void key; void value; }
}

export class ItemService {
  constructor(private repository: ItemRepository) {}
}
