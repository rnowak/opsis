import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Dismiss Stack (layered overlays)", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/dismiss-stack");
  });

  test("Escape closes only the topmost layer (dropdown first, then dialog)", async ({ page }) => {
    // Open dialog
    await testId(page, "open-dialog").click();
    await expect(page.locator("[data-slot='dialog-content']")).toBeVisible();

    // Open dropdown inside the dialog
    await testId(page, "dropdown-trigger").click();
    await expect(testId(page, "dropdown-item-1")).toBeVisible();

    // First Escape should close dropdown only
    await page.keyboard.press("Escape");
    await expect(testId(page, "dropdown-item-1")).toBeHidden();
    // Dialog should still be open
    await expect(page.locator("[data-slot='dialog-content']")).toBeVisible();

    // Second Escape should close dialog
    await page.keyboard.press("Escape");
    await expect(page.locator("[data-slot='dialog-content']")).toBeHidden();
    await expect(testId(page, "dialog-state")).toContainText("dialog:closed");
  });

  test("single overlay dismisses normally with Escape", async ({ page }) => {
    // Open dialog only
    await testId(page, "open-dialog").click();
    await expect(page.locator("[data-slot='dialog-content']")).toBeVisible();

    // Escape closes it
    await page.keyboard.press("Escape");
    await expect(page.locator("[data-slot='dialog-content']")).toBeHidden();
  });

  test("dropdown inside dialog opens and functions correctly", async ({ page }) => {
    // Open dialog
    await testId(page, "open-dialog").click();
    await expect(page.locator("[data-slot='dialog-content']")).toBeVisible();

    // Open dropdown
    await testId(page, "dropdown-trigger").click();
    await expect(testId(page, "dropdown-item-1")).toBeVisible();
    await expect(testId(page, "dropdown-item-2")).toBeVisible();
  });
});
