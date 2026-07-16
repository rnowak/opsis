import { test, expect } from "@playwright/test";

const BASE = "http://127.0.0.1:3101/test/stacked-dialog";

async function waitForWasm(page) {
  await page.goto(BASE);
  // Wait for WASM to hydrate by checking the button is interactive
  await page.waitForSelector("[data-testid='open-edit-dialog']", { timeout: 30_000 });
  await page.waitForTimeout(500);
}

test.describe("Stacked Dialogs Focus Trap", () => {
  test.beforeEach(async ({ page }) => {
    await waitForWasm(page);
  });

  test("confirmation dialog traps focus away from edit dialog inputs", async ({ page }) => {
    // Open the edit dialog
    await page.click("[data-testid='open-edit-dialog']");
    await page.waitForTimeout(200);

    // Verify edit dialog is visible
    const editDialog = page.locator("[data-slot='dialog-content']").first();
    await expect(editDialog).toBeVisible();

    // Open the confirmation dialog on top
    await page.click("[data-testid='edit-cancel']");
    await page.waitForTimeout(200);

    // Both dialogs should be open
    const dialogs = page.locator("[data-slot='dialog-content'][data-state='open']");
    await expect(dialogs).toHaveCount(2);

    // Try to focus an input in the edit dialog (behind the confirm dialog)
    await page.evaluate(() => {
      const input = document.querySelector("[data-testid='edit-input-1']") as HTMLElement;
      if (input) input.focus();
    });
    await page.waitForTimeout(150);

    // Focus should have been redirected into the confirmation dialog (topmost)
    const focusInConfirm = await page.evaluate(() => {
      const active = document.activeElement;
      const dialogs = document.querySelectorAll("[data-slot='dialog-content'][data-state='open']");
      const topmost = dialogs[dialogs.length - 1];
      return topmost?.contains(active) ?? false;
    });
    expect(focusInConfirm).toBe(true);
  });

  test("Tab cycles within confirmation dialog, not edit dialog", async ({ page }) => {
    // Open edit dialog, then confirmation
    await page.click("[data-testid='open-edit-dialog']");
    await page.waitForTimeout(200);
    await page.click("[data-testid='edit-cancel']");
    await page.waitForTimeout(200);

    // Tab several times
    for (let i = 0; i < 10; i++) {
      await page.keyboard.press("Tab");
    }

    // Focus should still be inside the confirmation dialog
    const focusInConfirm = await page.evaluate(() => {
      const active = document.activeElement;
      const dialogs = document.querySelectorAll("[data-slot='dialog-content'][data-state='open']");
      const topmost = dialogs[dialogs.length - 1];
      return topmost?.contains(active) ?? false;
    });
    expect(focusInConfirm).toBe(true);
  });

  test("closing confirmation returns to edit dialog", async ({ page }) => {
    // Open edit dialog, then confirmation
    await page.click("[data-testid='open-edit-dialog']");
    await page.waitForTimeout(200);
    await page.click("[data-testid='edit-cancel']");
    await page.waitForTimeout(200);

    // Close confirmation with "Keep Editing"
    await page.click("[data-testid='confirm-keep-editing']");
    await page.waitForTimeout(200);

    // Only the edit dialog should remain
    const dialogs = page.locator("[data-slot='dialog-content'][data-state='open']");
    await expect(dialogs).toHaveCount(1);

    // Edit dialog should still be visible
    await expect(page.locator("[data-testid='edit-input-1']")).toBeVisible();
  });
});
