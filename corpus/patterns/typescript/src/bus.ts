export interface Listener { notify(event: string): void }
export class MailListener implements Listener { notify(event: string): void { void event; } }
export class AuditListener implements Listener { notify(event: string): void { void event; } }
export class EventBus {
  private listeners: Listener[] = [];
  subscribe(listener: Listener): void { this.listeners.push(listener); }
  emit(event: string): void { this.listeners.forEach((l) => l.notify(event)); }
}
