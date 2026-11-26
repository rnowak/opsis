import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Tabs", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/tabs");
  });

  test.describe("horizontal tabs", () => {
    test("renders with correct ARIA roles", async ({ page }) => {
      const tablist = testId(page, "tabs-list");
      await expect(tablist).toHaveRole("tablist");
      await expect(tablist).toHaveAttribute("aria-orientation", "horizontal");

      const tab1 = testId(page, "tabs-trigger-1");
      await expect(tab1).toHaveRole("tab");
      await expect(tab1).toHaveAttribute("aria-selected", "true");

      const tab2 = testId(page, "tabs-trigger-2");
      await expect(tab2).toHaveRole("tab");
      await expect(tab2).toHaveAttribute("aria-selected", "false");
    });

    test("active tab has tabindex=0, inactive has tabindex=-1", async ({ page }) => {
      const tab1 = testId(page, "tabs-trigger-1");
      const tab2 = testId(page, "tabs-trigger-2");
      const tab3 = testId(page, "tabs-trigger-3");

      await expect(tab1).toHaveAttribute("tabindex", "0");
      await expect(tab2).toHaveAttribute("tabindex", "-1");
      await expect(tab3).toHaveAttribute("tabindex", "-1");
    });

    test("aria-controls links tab to panel", async ({ page }) => {
      const tab1 = testId(page, "tabs-trigger-1");
      const controlsId = await tab1.getAttribute("aria-controls");
      expect(controlsId).toBeTruthy();

      const panel = page.locator(`#${controlsId}`);
      await expect(panel).toHaveRole("tabpanel");
      await expect(panel).toContainText("Content for tab one");
    });

    test("inactive tabs still have a hidden panel that aria-controls resolves to", async ({ page }) => {
      const id = await testId(page, "tabs-trigger-2").getAttribute("aria-controls");
      const panel = page.locator(`#${id}`);
      await expect(panel).toHaveCount(1);
      await expect(panel).toBeHidden();
      await expect(panel).toBeEmpty();
    });

    test("panel has aria-labelledby pointing to tab", async ({ page }) => {
      const content1 = testId(page, "tabs-content-1");
      const labelledby = await content1.getAttribute("aria-labelledby");
      expect(labelledby).toBeTruthy();

      const tab = page.locator(`#${labelledby}`);
      await expect(tab).toHaveRole("tab");
    });

    test("clicking tab switches content", async ({ page }) => {
      await expect(testId(page, "tabs-content-1")).toBeVisible();
      await expect(testId(page, "tabs-content-2")).not.toBeVisible();

      await testId(page, "tabs-trigger-2").click();
      await expect(testId(page, "tabs-content-1")).not.toBeVisible();
      await expect(testId(page, "tabs-content-2")).toBeVisible();
    });

    test("data-state=active on selected tab", async ({ page }) => {
      await expect(testId(page, "tabs-trigger-1")).toHaveAttribute(
        "data-state",
        "active"
      );
      await expect(testId(page, "tabs-trigger-2")).toHaveAttribute(
        "data-state",
        "inactive"
      );

      await testId(page, "tabs-trigger-2").click();
      await expect(testId(page, "tabs-trigger-1")).toHaveAttribute(
        "data-state",
        "inactive"
      );
      await expect(testId(page, "tabs-trigger-2")).toHaveAttribute(
        "data-state",
        "active"
      );
    });

    test("ArrowRight moves focus to next tab (manual activation)", async ({ page }) => {
      await testId(page, "tabs-trigger-1").focus();
      await page.keyboard.press("ArrowRight");

      // Manual activation: arrow keys move focus only, don't select
      await expect(testId(page, "tabs-trigger-2")).toBeFocused();
      // Tab 1 remains selected until click/Enter
      await expect(testId(page, "tabs-trigger-1")).toHaveAttribute(
        "aria-selected",
        "true"
      );
    });

    test("ArrowLeft moves focus to previous tab", async ({ page }) => {
      // Start on tab 2
      await testId(page, "tabs-trigger-2").click();
      await testId(page, "tabs-trigger-2").focus();
      await page.keyboard.press("ArrowLeft");

      await expect(testId(page, "tabs-trigger-1")).toBeFocused();
    });

    test("ArrowRight wraps from last to first", async ({ page }) => {
      await testId(page, "tabs-trigger-3").click();
      await testId(page, "tabs-trigger-3").focus();
      await page.keyboard.press("ArrowRight");

      await expect(testId(page, "tabs-trigger-1")).toBeFocused();
    });

    test("ArrowLeft wraps from first to last", async ({ page }) => {
      await testId(page, "tabs-trigger-1").focus();
      await page.keyboard.press("ArrowLeft");

      await expect(testId(page, "tabs-trigger-3")).toBeFocused();
    });

    test("Home goes to first tab", async ({ page }) => {
      await testId(page, "tabs-trigger-3").click();
      await testId(page, "tabs-trigger-3").focus();
      await page.keyboard.press("Home");

      await expect(testId(page, "tabs-trigger-1")).toBeFocused();
    });

    test("End goes to last tab", async ({ page }) => {
      await testId(page, "tabs-trigger-1").focus();
      await page.keyboard.press("End");

      await expect(testId(page, "tabs-trigger-3")).toBeFocused();
    });
  });

  test.describe("vertical tabs", () => {
    test("has vertical aria-orientation", async ({ page }) => {
      const vtablist = testId(page, "vtabs-list");
      await expect(vtablist).toHaveAttribute("aria-orientation", "vertical");
    });

    test("ArrowDown moves focus in vertical orientation", async ({ page }) => {
      await testId(page, "vtabs-trigger-1").focus();
      await page.keyboard.press("ArrowDown");

      await expect(testId(page, "vtabs-trigger-2")).toBeFocused();
    });

    test("ArrowUp moves focus in vertical orientation", async ({ page }) => {
      await testId(page, "vtabs-trigger-2").click();
      await testId(page, "vtabs-trigger-2").focus();
      await page.keyboard.press("ArrowUp");

      await expect(testId(page, "vtabs-trigger-1")).toBeFocused();
    });

    test("ArrowRight does nothing in vertical orientation", async ({ page }) => {
      await testId(page, "vtabs-trigger-1").focus();
      await page.keyboard.press("ArrowRight");

      await expect(testId(page, "vtabs-trigger-1")).toBeFocused();
    });
  });
});
