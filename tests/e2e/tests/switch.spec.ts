import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Switch", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/switch");
  });

  test("has role=switch", async ({ page }) => {
    const sw = testId(page, "switch");
    await expect(sw).toHaveRole("switch");
  });

  test("starts unchecked with correct ARIA", async ({ page }) => {
    const sw = testId(page, "switch");
    await expect(sw).toHaveAttribute("aria-checked", "false");
    await expect(sw).toHaveAttribute("data-state", "unchecked");
    await expect(testId(page, "switch-state")).toHaveText("State: off");
  });

  test("toggles on click", async ({ page }) => {
    const sw = testId(page, "switch");
    await sw.click();

    await expect(sw).toHaveAttribute("aria-checked", "true");
    await expect(sw).toHaveAttribute("data-state", "checked");
    await expect(testId(page, "switch-state")).toHaveText("State: on");
  });

  test("toggles back on second click", async ({ page }) => {
    const sw = testId(page, "switch");
    await sw.click();
    await sw.click();

    await expect(sw).toHaveAttribute("aria-checked", "false");
    await expect(sw).toHaveAttribute("data-state", "unchecked");
    await expect(testId(page, "switch-state")).toHaveText("State: off");
  });

  test("toggles on Space key", async ({ page }) => {
    const sw = testId(page, "switch");
    await sw.focus();
    await page.keyboard.press("Space");

    await expect(sw).toHaveAttribute("aria-checked", "true");
    await expect(sw).toHaveAttribute("data-state", "checked");
    await expect(testId(page, "switch-state")).toHaveText("State: on");
  });

  test("toggles on Enter key", async ({ page }) => {
    const sw = testId(page, "switch");
    await sw.focus();
    await page.keyboard.press("Enter");

    await expect(sw).toHaveAttribute("aria-checked", "true");
    await expect(sw).toHaveAttribute("data-state", "checked");
    await expect(testId(page, "switch-state")).toHaveText("State: on");
  });

  test("thumb reflects data-state", async ({ page }) => {
    const thumb = page.locator("[data-slot='switch-thumb']");
    await expect(thumb).toHaveAttribute("data-state", "unchecked");

    await testId(page, "switch").click();
    await expect(thumb).toHaveAttribute("data-state", "checked");
  });
});
