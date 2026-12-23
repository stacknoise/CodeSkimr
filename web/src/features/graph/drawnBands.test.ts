import { describe, expect, it } from "vitest";
import { drawnBands } from "./geometry";

describe("drawnBands", () => {
  it("joins the layers of one row into one stripe and keeps the side lane as a column", () => {
    const drawn = drawnBands([
      { name: "app", rank: 0, y: 0, height: 80 },
      { name: "adapters", rank: 1, y: 80, height: 80 },
      { name: "i18n", rank: 1, y: 80, height: 80 },
      { name: "web", rank: 2, y: 0, height: 160, lane: true, x: 900, width: 200 },
      { name: "tools", rank: 2, y: 0, height: 160, lane: true, x: 900, width: 200 },
    ]);
    expect(drawn.map((band) => band.name)).toEqual(["app", "adapters · i18n", "web · tools"]);
    expect(drawn[1]).toMatchObject({ lane: false, x: null, width: null });
    expect(drawn[2]).toMatchObject({ lane: true, x: 900, width: 200 });
  });

  it("lets a row stripe end before the side lane when the server gives its width", () => {
    const drawn = drawnBands([{ name: "app", rank: 0, y: 0, height: 80, width: 880 }]);
    expect(drawn[0]).toMatchObject({ lane: false, x: null, width: 880 });
  });
});
