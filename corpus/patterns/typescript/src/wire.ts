export interface Wire { id: string }
export interface UserWire extends Wire { name: string }
export interface TaskWire extends Wire { title: string }

export class ApiClient {
  fetch(kind: string): Wire { return { id: kind }; }
  push(item: Wire): void { void item; }
}
