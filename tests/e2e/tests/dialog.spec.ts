import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Dialog", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/dialog");
  });

  test("opens when trigger is clicked", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    await expect(page.locator("[data-slot='dialog-content']")).toBeVisible();
  });

  test("has correct ARIA attributes when open", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    const content = page.locator("[data-slot='dialog-content']");
    await expect(content).toHaveRole("dialog");
    await expect(content).toHaveAttribute("aria-modal", "true");

    // aria-labelledby points to the title
    const labelledby = await content.getAttribute("aria-labelledby");
    expect(labelledby).toBeTruthy();
    const title = page.locator(`#${labelledby}`);
    await expect(title).toHaveText("Test Dialog");

    // aria-describedby points to the description
    const describedby = await content.getAttribute("aria-describedby");
    expect(describedby).toBeTruthy();
    const desc = page.locator(`#${describedby}`);
    await expect(desc).toContainText("test dialog with focusable elements");
  });

  test("overlay has aria-hidden", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    const overlay = page.locator("[data-slot='dialog-overlay']");
    await expect(overlay).toHaveAttribute("aria-hidden", "true");
  });

  test("auto-focuses first focusable element on open", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    // Wait for the auto-focus requestAnimationFrame
    await page.waitForTimeout(100);
    // The close button (X) is typically the first focusable, or the first input
    const focused = await page.evaluate(() => {
      const el = document.activeElement;
      return el?.getAttribute("data-testid") || el?.getAttribute("data-slot") || el?.tagName;
    });
    // Should be focused inside the dialog content
    const isInsideDialog = await page.evaluate(() => {
      const active = document.activeElement;
      const dialog = document.querySelector("[data-slot='dialog-content']");
      return dialog?.contains(active) ?? false;
    });
    expect(isInsideDialog).toBe(true);
  });

  test("traps focus with Tab cycling", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    await page.waitForTimeout(100);

    // Collect all focusable elements in the dialog
    const focusableCount = await page.evaluate(() => {
      const dialog = document.querySelector("[data-slot='dialog-content']");
      if (!dialog) return 0;
      return dialog.querySelectorAll(
        "a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])"
      ).length;
    });
    expect(focusableCount).toBeGreaterThan(1);

    // Tab through all elements and verify we wrap back
    for (let i = 0; i < focusableCount + 1; i++) {
      await page.keyboard.press("Tab");
    }

    // After cycling through all + 1, we should be back inside the dialog
    const stillInDialog = await page.evaluate(() => {
      const active = document.activeElement;
      const dialog = document.querySelector("[data-slot='dialog-content']");
      return dialog?.contains(active) ?? false;
    });
    expect(stillInDialog).toBe(true);
  });

  test("traps focus with Shift+Tab cycling", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    await page.waitForTimeout(100);

    // Shift+Tab should also stay inside the dialog
    for (let i = 0; i < 10; i++) {
      await page.keyboard.press("Shift+Tab");
    }

    const stillInDialog = await page.evaluate(() => {
      const active = document.activeElement;
      const dialog = document.querySelector("[data-slot='dialog-content']");
      return dialog?.contains(active) ?? false;
    });
    expect(stillInDialog).toBe(true);
  });

  test("closes on Escape and restores focus", async ({ page, browserName }) => {
    // WebKit/macOS doesn't reliably restore focus to buttons due to platform
    // keyboard navigation defaults (buttons aren't Tab-focusable without system prefs)
    test.fixme(
      browserName === "webkit",
      "WebKit macOS focus restoration requires system keyboard navigation enabled"
    );
    const trigger = testId(page, "dialog-trigger");
    await trigger.click();
    await page.waitForTimeout(100);

    await page.keyboard.press("Escape");
    await expect(page.locator("[data-slot='dialog-content']")).not.toBeVisible();

    // Focus should be restored to the trigger
    await page.waitForTimeout(500);
    await expect(trigger).toBeFocused();
  });

  test("closes on overlay click", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    await expect(page.locator("[data-slot='dialog-content']")).toBeVisible();

    // Click the overlay area outside the content (top-left corner)
    await page.locator("[data-slot='dialog-overlay']").click({
      position: { x: 10, y: 10 },
      force: true,
    });
    await expect(page.locator("[data-slot='dialog-content']")).not.toBeVisible();
  });

  test("closes on close button click", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    const content = page.locator("[data-slot='dialog-content']");
    await expect(content).toBeVisible();

    // The built-in close button is a Button with aria-label="Close"
    await content.locator("button[aria-label='Close']").click();
    await expect(content).not.toBeVisible();
  });

  test("locks body scroll when open", async ({ page }) => {
    // Body should not be locked before opening
    const overflowBefore = await page.evaluate(
      () => document.body.style.overflow
    );
    expect(overflowBefore).not.toBe("hidden");

    await testId(page, "dialog-trigger").click();
    await page.waitForTimeout(100);

    const overflowWhileOpen = await page.evaluate(
      () => document.body.style.overflow
    );
    expect(overflowWhileOpen).toBe("hidden");

    await page.keyboard.press("Escape");
    await page.waitForTimeout(100);

    const overflowAfterClose = await page.evaluate(
      () => document.body.style.overflow
    );
    expect(overflowAfterClose).not.toBe("hidden");
  });

  test("data-state is open when visible", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    await expect(
      page.locator("[data-slot='dialog-content']")
    ).toHaveAttribute("data-state", "open");
    await expect(
      page.locator("[data-slot='dialog-overlay']")
    ).toHaveAttribute("data-state", "open");
  });

  test("confirm button fires action and closes", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    const content = page.locator("[data-slot='dialog-content']");
    await expect(content).toBeVisible();

    await testId(page, "dialog-confirm").click();
    await expect(content).not.toBeVisible();
    await expect(testId(page, "dialog-action-status")).toHaveText("Action performed");
  });

  test("redirects focus into dialog when focus escapes", async ({ page }) => {
    await testId(page, "dialog-trigger").click();
    await page.waitForTimeout(100);

    // Programmatically move focus to an element outside the dialog
    await page.evaluate(() => {
      const trigger = document.querySelector("[data-testid='dialog-trigger']");
      if (trigger instanceof HTMLElement) trigger.focus();
    });
    // The focusin listener should redirect focus back into the dialog
    await page.waitForTimeout(100);

    const insideDialog = await page.evaluate(() => {
      const active = document.activeElement;
      const dialog = document.querySelector("[data-slot='dialog-content']");
      return dialog?.contains(active) ?? false;
    });
    expect(insideDialog).toBe(true);
  });

  test("all close paths go through on_open_change and respect a veto", async ({ page }) => {
    const content = page.locator("[data-slot='dialog-content']");
    await testId(page, "veto-trigger").click();
    await expect(content).toBeVisible();
    await expect(testId(page, "veto-requests")).toHaveText("open;");

    await testId(page, "veto-cancel").click();
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: "Close" }).first().click();
    await expect(testId(page, "veto-requests")).toHaveText("open;close;close;close;");
    await expect(content).toBeVisible();
  });

  test("trigger/close wrappers add no nested buttons and trigger exposes popup state", async ({ page }) => {
    const trigger = testId(page, "veto-trigger");
    await expect(trigger).toHaveAttribute("aria-haspopup", "dialog");
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await trigger.click();
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
    const nested = await page.locator("button button").count();
    expect(nested).toBe(0);
  });

  test("aria-describedby is only set when a description exists", async ({ page }) => {
    await testId(page, "veto-trigger").click();
    const content = page.locator("[data-slot='dialog-content']");
    await expect(content).not.toHaveAttribute("aria-describedby", /.+/);
  });
});
