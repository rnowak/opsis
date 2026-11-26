import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Collapsible", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/collapsible");
  });

  test("starts closed by default", async ({ page }) => {
    const root = page.locator("[data-slot='collapsible']");
    await expect(root).toHaveAttribute("data-state", "closed");
  });

  test("opens on trigger click", async ({ page }) => {
    await testId(page, "collapsible-trigger").click();

    const root = page.locator("[data-slot='collapsible']");
    await expect(root).toHaveAttribute("data-state", "open");
    await expect(testId(page, "collapsible-content")).toBeVisible();
  });

  test("closes on second trigger click", async ({ page }) => {
    await testId(page, "collapsible-trigger").click();
    await expect(
      page.locator("[data-slot='collapsible']")
    ).toHaveAttribute("data-state", "open");

    await testId(page, "collapsible-trigger").click();
    await expect(
      page.locator("[data-slot='collapsible']")
    ).toHaveAttribute("data-state", "closed");
  });

  test("trigger has data-slot", async ({ page }) => {
    const trigger = testId(page, "collapsible-trigger");
    await expect(trigger).toHaveAttribute("data-slot", "collapsible-trigger");
  });

  test("content has data-state reflecting open/closed", async ({ page }) => {
    const content = page.locator("[data-slot='collapsible-content']");
    await expect(content).toHaveAttribute("data-state", "closed");

    await testId(page, "collapsible-trigger").click();
    await expect(content).toHaveAttribute("data-state", "open");
  });

  test("opens on Enter key", async ({ page }) => {
    await testId(page, "collapsible-trigger").focus();
    await page.keyboard.press("Enter");

    await expect(
      page.locator("[data-slot='collapsible']")
    ).toHaveAttribute("data-state", "open");
  });

  test("opens on Space key", async ({ page }) => {
    await testId(page, "collapsible-trigger").focus();
    await page.keyboard.press("Space");

    await expect(
      page.locator("[data-slot='collapsible']")
    ).toHaveAttribute("data-state", "open");
  });

  test("toggles with Space key", async ({ page }) => {
    const trigger = testId(page, "collapsible-trigger");
    await trigger.focus();

    await page.keyboard.press("Space");
    await expect(
      page.locator("[data-slot='collapsible']")
    ).toHaveAttribute("data-state", "open");

    await page.keyboard.press("Space");
    await expect(
      page.locator("[data-slot='collapsible']")
    ).toHaveAttribute("data-state", "closed");
  });

  test("trigger exposes expanded/controls and closed content is inert", async ({ page }) => {
    const trigger = testId(page, "collapsible-trigger");
    const content = page.locator("[data-slot='collapsible-content']");
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    const id = await trigger.getAttribute("aria-controls");
    expect(id).toBeTruthy();
    await expect(page.locator(`#${id}`)).toHaveCount(1);
    await expect(content).toHaveAttribute("inert", "");

    await trigger.click();
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
    await expect(content).not.toHaveAttribute("inert", "");
  });
});
