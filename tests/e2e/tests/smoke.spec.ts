import { test, expect } from "./fixtures";

test.describe("smoke tests", () => {
  test("demo app loads and becomes ready", async ({ page }) => {
    await page.goto("/");
    await page.waitForSelector("[data-ready=true]", { timeout: 30_000 });
    expect(await page.title()).toBeTruthy();
  });

  const routes = [
    "dialog",
    "sheet",
    "dropdown",
    "command",
    "select",
    "tabs",
    "tooltip",
    "popover",
    "radio-group",
    "collapsible",
    "switch",
    "checkbox",
  ];

  for (const route of routes) {
    test(`test route /test/${route} loads`, async ({ page }) => {
      await page.goto(`/test/${route}`);
      await page.waitForSelector("[data-ready=true]", { timeout: 30_000 });
      const testId = `${route}-page`;
      await expect(page.getByTestId(testId)).toBeVisible();
    });
  }
});
