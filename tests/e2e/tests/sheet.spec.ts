import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Sheet", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/sheet");
  });

  test("opens when trigger is clicked", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    await expect(page.locator("[data-slot='sheet-content']")).toBeVisible();
  });

  test("has correct ARIA attributes when open", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    const content = page.locator("[data-slot='sheet-content']");
    await expect(content).toHaveRole("dialog");
    await expect(content).toHaveAttribute("aria-modal", "true");

    const labelledby = await content.getAttribute("aria-labelledby");
    expect(labelledby).toBeTruthy();
    const title = page.locator(`#${labelledby}`);
    await expect(title).toHaveText("Test Sheet");
  });

  test("overlay has aria-hidden", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    const overlay = page.locator("[data-slot='sheet-overlay']");
    await expect(overlay).toHaveAttribute("aria-hidden", "true");
  });

  test("auto-focuses first focusable element on open", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    await page.waitForTimeout(100);

    const isInsideSheet = await page.evaluate(() => {
      const active = document.activeElement;
      const sheet = document.querySelector("[data-slot='sheet-content']");
      return sheet?.contains(active) ?? false;
    });
    expect(isInsideSheet).toBe(true);
  });

  test("traps focus with Tab cycling", async ({ page, browserName }) => {
    test.fixme(
      browserName === "webkit",
      "WebKit macOS Tab navigation for buttons requires system keyboard navigation enabled"
    );
    await testId(page, "sheet-trigger").click();
    await page.waitForTimeout(300);

    const focusableCount = await page.evaluate(() => {
      const sheet = document.querySelector("[data-slot='sheet-content']");
      if (!sheet) return 0;
      return sheet.querySelectorAll(
        "a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])"
      ).length;
    });
    expect(focusableCount).toBeGreaterThan(1);

    // Tab through all + extra and verify we stay inside
    for (let i = 0; i < focusableCount + 2; i++) {
      await page.keyboard.press("Tab");
      await page.waitForTimeout(50);
    }

    const stillInSheet = await page.evaluate(() => {
      const active = document.activeElement;
      const sheet = document.querySelector("[data-slot='sheet-content']");
      return sheet?.contains(active) ?? false;
    });
    expect(stillInSheet).toBe(true);
  });

  test("closes on Escape and restores focus", async ({ page, browserName }) => {
    test.fixme(
      browserName === "webkit",
      "WebKit macOS focus restoration requires system keyboard navigation enabled"
    );
    const trigger = testId(page, "sheet-trigger");
    await trigger.click();
    await page.waitForTimeout(100);

    await page.keyboard.press("Escape");
    await expect(page.locator("[data-slot='sheet-content']")).not.toBeVisible();

    // WebKit needs extra time for focus restoration
    await page.waitForTimeout(500);
    await expect(trigger).toBeFocused();
  });

  test("closes on overlay click", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    await expect(page.locator("[data-slot='sheet-content']")).toBeVisible();

    await page.locator("[data-slot='sheet-overlay']").click({ force: true });
    await expect(page.locator("[data-slot='sheet-content']")).not.toBeVisible();
  });

  test("closes on close button click", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    const content = page.locator("[data-slot='sheet-content']");
    await expect(content).toBeVisible();

    await content.locator("button[aria-label='Close']").click();
    await expect(content).not.toBeVisible();
  });

  test("locks body scroll when open", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    await page.waitForTimeout(100);

    const overflow = await page.evaluate(() => document.body.style.overflow);
    expect(overflow).toBe("hidden");

    await page.keyboard.press("Escape");
    await page.waitForTimeout(100);

    const overflowAfter = await page.evaluate(() => document.body.style.overflow);
    expect(overflowAfter).not.toBe("hidden");
  });

  test("has data-state=open and data-side attribute", async ({ page }) => {
    await testId(page, "sheet-trigger").click();
    const content = page.locator("[data-slot='sheet-content']");
    await expect(content).toHaveAttribute("data-state", "open");
    // Default side is "right"
    await expect(content).toHaveAttribute("data-side", /.+/);
  });
});
