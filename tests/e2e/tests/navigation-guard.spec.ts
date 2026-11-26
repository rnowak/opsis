import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("NavigationGuard", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/navigation-guard");
  });

  test("clean page navigates without a prompt", async ({ page }) => {
    await testId(page, "nav-internal").click();
    await expect(page).toHaveURL(/\/test\/switch$/);
  });

  test("dirty page: Stay keeps the page, Leave navigates once", async ({ page }) => {
    await testId(page, "nav-dirty").click();
    await testId(page, "nav-internal").click();
    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible();
    await dialog.getByRole("button", { name: "Stay" }).click();
    await expect(dialog).toBeHidden();
    await expect(page).toHaveURL(/\/test\/navigation-guard$/);
    await expect(testId(page, "nav-dirty")).toHaveText("dirty");

    const urls: string[] = [];
    page.on("framenavigated", (f) => f === page.mainFrame() && urls.push(f.url()));
    await testId(page, "nav-internal").click();
    await page.getByRole("dialog").getByRole("button", { name: "Leave" }).click();
    await expect(page).toHaveURL(/\/test\/switch$/);
    expect(urls.filter((u) => u.endsWith("/test/switch")).length).toBe(1);
  });

  test("an origin that merely starts with ours is not treated as internal", async ({ page }) => {
    await page.route("**/*evil.test/**", (r) => r.fulfill({ body: "external" }));
    await testId(page, "nav-dirty").click();
    await testId(page, "nav-deceptive").click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });

  test("dirty page requests the native unload warning; clean does not", async ({ page }) => {
    const types: string[] = [];
    page.on("dialog", async (d) => {
      types.push(d.type());
      await d.dismiss();
    });
    await page.evaluate(() => {
      const e = new Event("beforeunload", { cancelable: true });
      (window as any).__clean = window.dispatchEvent(e);
    });
    expect(await page.evaluate(() => (window as any).__clean)).toBe(true);
    await testId(page, "nav-dirty").click();
    await page.evaluate(() => {
      const e = new Event("beforeunload", { cancelable: true });
      (window as any).__dirty = window.dispatchEvent(e);
    });
    expect(await page.evaluate(() => (window as any).__dirty)).toBe(false);
  });
});
