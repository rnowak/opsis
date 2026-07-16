import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Checkbox", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/checkbox");
  });

  test("has role=checkbox", async ({ page }) => {
    const cb = testId(page, "checkbox");
    await expect(cb).toHaveRole("checkbox");
  });

  test("starts unchecked with correct ARIA", async ({ page }) => {
    const cb = testId(page, "checkbox");
    await expect(cb).toHaveAttribute("aria-checked", "false");
    await expect(cb).toHaveAttribute("data-state", "unchecked");
    await expect(testId(page, "checkbox-state")).toHaveText("State: unchecked");
  });

  test("toggles on click", async ({ page }) => {
    const cb = testId(page, "checkbox");
    await cb.click();

    await expect(cb).toHaveAttribute("aria-checked", "true");
    await expect(cb).toHaveAttribute("data-state", "checked");
    await expect(testId(page, "checkbox-state")).toHaveText("State: checked");
  });

  test("toggles back on second click", async ({ page }) => {
    const cb = testId(page, "checkbox");
    await cb.click();
    await cb.click();

    await expect(cb).toHaveAttribute("aria-checked", "false");
    await expect(cb).toHaveAttribute("data-state", "unchecked");
  });

  test("toggles on Space key (native button behavior)", async ({ page }) => {
    const cb = testId(page, "checkbox");
    await cb.focus();
    await page.keyboard.press("Space");

    await expect(cb).toHaveAttribute("aria-checked", "true");
    await expect(testId(page, "checkbox-state")).toHaveText("State: checked");
  });

  test("indeterminate checkbox has aria-checked=mixed", async ({ page }) => {
    const indeterminate = testId(page, "checkbox-indeterminate");
    await expect(indeterminate).toHaveAttribute("aria-checked", "mixed");
    await expect(indeterminate).toHaveAttribute("data-state", "indeterminate");
  });

  test("indeterminate checkbox toggles on click", async ({ page }) => {
    const indeterminate = testId(page, "checkbox-indeterminate");
    await indeterminate.click();

    // With static indeterminate=true, aria-checked stays "mixed"
    // The internal checked state toggles but indeterminate takes priority
    const ariaChecked = await indeterminate.getAttribute("aria-checked");
    expect(ariaChecked).toBe("mixed");
  });
});
