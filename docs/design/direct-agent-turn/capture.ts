#!/usr/bin/env -S deno run -A
/**
 * Capture the reference frames of the direct-agent pane from the design page beside this file.
 *
 * Usage: capture.ts <out-dir>
 *
 * Writes `<out-dir>/wide-<scene>.png` and `narrow-<scene>.png` for each scene that
 * `efforts/direct-agent-experience.md`, "How to judge the result", names, plus the states before the prompt that its
 * idle to listening to upload check needs. Compare them with the app's rendering by eye. They are not test baselines.
 * The page is a frozen copy so later edits to the published one can't move the target under a running plan.
 *
 * Needs Google Chrome. Pass its path in `CHROME` when it isn't at the usual Linux place.
 */
import { chromium } from "npm:playwright-core@1.64.1";

/** Chapter buttons as the page labels them. */
const SCENES = [
  "Opening",
  "Listening",
  "Upload",
  "Prompt",
  "Thinking",
  "Approval",
  "Voice + approval",
  "Failure",
  "Edit",
  "Reply",
  "3 min later",
];

/** Browser widths. The pane is about 80 px narrower, which makes `narrow` close to the app's 720 px wide minimum. */
const WIDTHS = { wide: 1100, narrow: 520 };

const [out] = Deno.args;
if (!out) {
  console.error("usage: capture.ts <out-dir>");
  Deno.exit(2);
}
await Deno.mkdir(out, { recursive: true });
const browser = await chromium.launch({ executablePath: Deno.env.get("CHROME") ?? "/usr/bin/google-chrome" });
try {
  await Promise.all(
    Object.entries(WIDTHS).map(async ([name, width]) => {
      // The page animates a cursor and a level meter. Reduced motion makes each scene a still.
      const page = await browser.newPage({ viewport: { width, height: 1000 }, reducedMotion: "reduce" });
      await page.goto(new URL("index.html", import.meta.url).href, { waitUntil: "networkidle" });
      for (const scene of SCENES) {
        await page.getByRole("button", { name: scene, exact: true }).click();
        await page.waitForTimeout(150);
        const slug = scene.toLowerCase().replaceAll(/[^a-z0-9]+/g, "-");
        await page.locator("#screen").screenshot({ path: `${out}/${name}-${slug}.png` });
      }
    }),
  );
} finally {
  await browser.close();
}
