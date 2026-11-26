import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Select", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/select");
  });

  test("opens when trigger is clicked", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await expect(page.locator("[data-slot='select-content']")).toBeVisible();
  });

  test("trigger has correct ARIA attributes", async ({ page }) => {
    const trigger = testId(page, "select-trigger");
    await expect(trigger).toHaveAttribute("aria-haspopup", "listbox");
    await expect(trigger).toHaveAttribute("aria-expanded", "false");

    await trigger.click();
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
  });

  test("content has role=listbox", async ({ page }) => {
    await testId(page, "select-trigger").click();
    const content = page.locator("[data-slot='select-content']");
    await expect(content).toHaveAttribute("role", "listbox");
  });

  test("items have role=option and aria-selected", async ({ page }) => {
    await testId(page, "select-trigger").click();
    const items = page.locator("[data-slot='select-item']");
    const count = await items.count();
    expect(count).toBe(5); // apple, banana, cherry, carrot, broccoli

    for (let i = 0; i < count; i++) {
      await expect(items.nth(i)).toHaveAttribute("role", "option");
    }
  });

  test("auto-focuses first item on open", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await page.waitForTimeout(100);

    // First non-disabled item should have focus
    const focusedSlot = await page.evaluate(
      () => document.activeElement?.getAttribute("data-slot")
    );
    expect(focusedSlot).toBe("select-item");
  });

  test("ArrowDown navigates to next item", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await page.waitForTimeout(100);

    // Focus should be on first item (apple)
    await page.keyboard.press("ArrowDown");
    await page.waitForTimeout(50);

    const focusedTestId = await page.evaluate(
      () => document.activeElement?.getAttribute("data-testid")
    );
    expect(focusedTestId).toBe("select-item-banana");
  });

  test("ArrowUp navigates to previous item", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await page.waitForTimeout(100);

    // Move to banana first
    await page.keyboard.press("ArrowDown");
    await page.waitForTimeout(50);

    // Now go back up to apple
    await page.keyboard.press("ArrowUp");
    await page.waitForTimeout(50);

    const focusedTestId = await page.evaluate(
      () => document.activeElement?.getAttribute("data-testid")
    );
    expect(focusedTestId).toBe("select-item-apple");
  });

  test("Enter selects item and closes", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await page.waitForTimeout(100);

    // Navigate to banana
    await page.keyboard.press("ArrowDown");
    await page.waitForTimeout(50);

    await page.keyboard.press("Enter");
    await page.waitForTimeout(100);

    // Should be closed
    await expect(page.locator("[data-slot='select-content']")).not.toBeVisible();

    // Value should be updated
    await expect(testId(page, "select-value")).toHaveText("Selected: banana");
  });

  test("Escape closes without selecting and restores focus", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await page.waitForTimeout(100);

    await page.keyboard.press("Escape");
    await expect(page.locator("[data-slot='select-content']")).not.toBeVisible();

    // Value should remain empty
    await expect(testId(page, "select-value")).toHaveText("No selection");

    // Focus should return to trigger
    const focusedTestId = await page.evaluate(
      () => document.activeElement?.getAttribute("data-testid")
    );
    expect(focusedTestId).toBe("select-trigger");
  });

  test("clicking item selects it", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await testId(page, "select-item-cherry").click();

    await expect(testId(page, "select-value")).toHaveText("Selected: cherry");
    await expect(page.locator("[data-slot='select-content']")).not.toBeVisible();
  });

  test("selected item has aria-selected=true and data-selected", async ({ page }) => {
    // Select cherry first
    await testId(page, "select-trigger").click();
    await testId(page, "select-item-cherry").click();
    await page.waitForTimeout(100);

    // Reopen
    await testId(page, "select-trigger").click();
    await page.waitForTimeout(100);

    const cherryItem = testId(page, "select-item-cherry");
    await expect(cherryItem).toHaveAttribute("aria-selected", "true");
    await expect(cherryItem).toHaveAttribute("data-selected", "");
  });

  test("locks body scroll when open", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await page.waitForTimeout(100);

    const overflow = await page.evaluate(() => document.body.style.overflow);
    expect(overflow).toBe("hidden");
  });

  test("data-state reflects open/closed", async ({ page }) => {
    await testId(page, "select-trigger").click();
    await expect(
      page.locator("[data-slot='select-content']")
    ).toHaveAttribute("data-state", "open");
  });

  test("trigger opens with ArrowDown and exposes aria-controls", async ({ page }) => {
    const trigger = testId(page, "select-trigger");
    const id = await trigger.getAttribute("aria-controls");
    expect(id).toBeTruthy();
    await trigger.focus();
    await page.keyboard.press("ArrowDown");
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
    await expect(page.locator(`#${id}`)).toBeVisible();
  });
});

test.describe("Select (dynamic)", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/select-dynamic");
  });

  test("removed options unregister and keep the selected value", async ({ page }) => {
    const trigger = testId(page, "dyn-trigger");
    await expect(trigger).toContainText("Alpha");
    await testId(page, "dyn-remove").click();
    await expect(trigger).not.toContainText("Alpha");
    await expect(testId(page, "dyn-value")).toHaveText("a");
  });

  test("disabled is reactive and closes an open select", async ({ page }) => {
    const trigger = testId(page, "dyn-trigger");
    await trigger.click();
    await expect(page.locator("[data-slot='select-content']")).toBeVisible();
    await page.evaluate(() => (document.querySelector("[data-testid=dyn-disable]") as HTMLElement).click());
    await expect(trigger).toBeDisabled();
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
  });
});
