import { createSignal } from "solid-js";
import { failed, type Failure } from "../explorer/failure";

/** The state of a call that a button starts: whether it runs and how it failed (`clear` forgets the failure). `onDone` runs after
 * a call that went through. */
export function createCommandRun(call: () => Promise<void>, onDone: () => void) {
  const [busy, setBusy] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const run = async () => {
    setBusy(true);
    setFailure(null);
    try {
      await call();
      onDone();
    } catch (error) {
      setFailure(failed(error));
    } finally {
      setBusy(false);
    }
  };
  const clear = () => setFailure(null);
  return { busy, failure, run, clear };
}
