import { describe, expect, it } from "vitest";
import { answerAlert, showAlert, useAlerts } from "./alerts";

const alert = (title: string) => ({ icon: "error" as const, title, message: "", buttons: [{ id: "ok", label: "OK" }] });

describe("alerts", () => {
  it("shows one alert at a time and resolves with the button clicked", async () => {
    const first = showAlert(alert("1"));
    const second = showAlert(alert("2"));
    expect(useAlerts.getState().current?.title).toBe("1");
    answerAlert("ok");
    expect(await first).toBe("ok");
    expect(useAlerts.getState().current?.title).toBe("2");
    answerAlert(null);
    expect(await second).toBeNull();
    expect(useAlerts.getState().current).toBeNull();
  });
});
