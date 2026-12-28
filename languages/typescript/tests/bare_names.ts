interface Cell {
  id: string;
  size: number;
}

function first(pairs: [string, number][]): string {
  const [id] = pairs[0];
  return id;
}

function build(id: string): Cell {
  return { id, size: 0 };
}

function read(cell: Cell): string {
  return cell.id;
}
