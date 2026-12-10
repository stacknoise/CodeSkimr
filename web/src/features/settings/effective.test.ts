import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EffectiveSettings } from "./effective";

const reads: ((answer: EffectiveSettings) => void)[] = [];

vi.mock("../../shared/api/commands", () => ({
  runCommand: () => new Promise<EffectiveSettings>((done) => reads.push(done)),
}));

const { effectiveSettings, loadEffectiveSettings } = await import("./effective");

function listing(value: string): EffectiveSettings {
  return {
    user_file: null,
    overrides: [],
    installed_memory_mb: null,
    settings: [
      {
        key: "scan.max_workers",
        value,
        origin: "default",
        hidden: false,
        default: "0",
        edit: "scan",
        pending: null,
      },
    ],
  };
}

describe("loadEffectiveSettings", () => {
  beforeEach(() => {
    reads.length = 0;
  });

  it("drops the answer of an older read that arrives after a newer one", async () => {
    const older = loadEffectiveSettings();
    const newer = loadEffectiveSettings();
    reads[1]?.(listing("3"));
    await newer;
    reads[0]?.(listing("0"));
    await older;
    expect(effectiveSettings()?.settings[0]?.value).toBe("3");
  });

  it("keeps the object on the screen when the answer says the same", async () => {
    const first = loadEffectiveSettings();
    reads[0]?.(listing("5"));
    await first;
    const shown = effectiveSettings();
    const again = loadEffectiveSettings();
    reads[1]?.(listing("5"));
    await again;
    expect(effectiveSettings()).toBe(shown);
  });
});
