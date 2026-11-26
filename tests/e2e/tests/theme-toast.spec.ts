import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Theme mode", () => {
  test.beforeEach(async ({ page }) => {
    await page.emulateMedia({ colorScheme: "light" });
    await gotoReady(page, "/test/theme-toast");
    await page.evaluate(() => localStorage.clear());
    await page.reload();
    await page.waitForSelector("[data-ready=true]");
  });

  test("System mode follows OS changes, explicit modes do not", async ({ page }) => {
    const html = page.locator("html");
    await page.getByRole("button", { name: "Toggle theme" }).click();
    await page.getByRole("menuitem", { name: "System" }).click();
    await expect(html).not.toHaveClass(/dark/);
    await page.emulateMedia({ colorScheme: "dark" });
    await expect(html).toHaveClass(/dark/);
    await page.emulateMedia({ colorScheme: "light" });
    await expect(html).not.toHaveClass(/dark/);

    await page.getByRole("button", { name: "Toggle theme" }).click();
    await page.getByRole("menuitem", { name: "Light" }).click();
    await page.emulateMedia({ colorScheme: "dark" });
    await expect(html).not.toHaveClass(/dark/);
  });

  test("offers Light, Dark and System", async ({ page }) => {
    await page.getByRole("button", { name: "Toggle theme" }).click();
    await expect(page.getByRole("menuitem")).toHaveText([/Light/, /Dark/, /System/]);
  });
});

test.describe("Toast announcements", () => {
  test("announces via persistent live regions and closes with a button", async ({ page }) => {
    await gotoReady(page, "/test/theme-toast");
    const polite = page.locator("[data-slot=live-region][role=status]");
    const assertive = page.locator("[data-slot=live-region][role=alert]");
    await expect(polite).toHaveCount(1);
    await testId(page, "toast-info").click();
    await expect(polite).toContainText("Saved");
    await expect(assertive).toHaveText("");
    await testId(page, "toast-error").click();
    await expect(assertive).toContainText("Failed");
    await expect(page.locator("[data-slot=toast][aria-live]")).toHaveCount(0);

    const close = page.locator("[data-slot=toast]").first().getByRole("button", { name: "Close" });
    await expect(close).toHaveAttribute("type", "button");
    await close.focus();
    await page.keyboard.press("Enter");
    await expect(page.locator("[data-slot=toast]")).toHaveCount(1);
  });
});
