import { test, expect, gotoReady } from "./fixtures";
import AxeBuilder from "@axe-core/playwright";

const routes = [
  { path: "/test/dialog", name: "dialog" },
  { path: "/test/sheet", name: "sheet" },
  { path: "/test/select", name: "select" },
  { path: "/test/tabs", name: "tabs" },
  { path: "/test/collapsible", name: "collapsible" },
  { path: "/test/switch", name: "switch" },
  { path: "/test/checkbox", name: "checkbox" },
  { path: "/test/dropdown", name: "dropdown" },
  { path: "/test/command", name: "command" },
  { path: "/test/tooltip", name: "tooltip" },
  { path: "/test/popover", name: "popover" },
  { path: "/test/radio-group", name: "radio-group" },
];

test.describe("Axe WCAG 2.1 AA scan", () => {
  for (const { path, name } of routes) {
    test(`${name} page passes automated accessibility checks`, async ({
      page,
    }) => {
      await gotoReady(page, path);

      const results = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
        .analyze();

      const violations = results.violations.map((v) => ({
        id: v.id,
        impact: v.impact,
        description: v.description,
        nodes: v.nodes.length,
        targets: v.nodes
          .slice(0, 3)
          .map((n) => n.target.toString()),
      }));

      if (violations.length > 0) {
        console.log(
          `\nAxe violations for ${name}:\n${JSON.stringify(violations, null, 2)}`
        );
      }

      expect(
        results.violations,
        `${name}: ${results.violations.length} accessibility violation(s) found`
      ).toHaveLength(0);
    });
  }
});
