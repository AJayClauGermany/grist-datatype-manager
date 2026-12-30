import { render, screen, waitFor, within } from "@testing-library/svelte";
import { userEvent } from "@testing-library/user-event";
import { expect } from "vite-plus/test";

import App from "../../App.svelte";
import type { PlatformLayer } from "../platform/platform.ts";
import { WebPlatform } from "../platform/web/index.ts";
import Root from "../Root.svelte";

export const start = (platform: PlatformLayer = WebPlatform) =>
  render(Root, { component: App, platform });

export const button = (name: string | RegExp, inside: HTMLElement = document.body) =>
  within(inside).findByRole("button", { name });

/** Clicks a button, once that is possible. */
export const click = async (name: string | RegExp, inside?: HTMLElement) => {
  const found = await button(name, inside);
  await waitFor(() => {
    expect(found).toBeEnabled();
  });
  await userEvent.click(found);
};

/** Opens "studio.grist", and one of its parts. */
export const open = async (part: string, platform?: PlatformLayer) => {
  start(platform);
  await click("Open a document…");
  await click(part);
};

/** What the page says about one column, such as "Tasks · Cost". */
export const column = async (name: string) => {
  const heading = await screen.findByRole("heading", { name });
  const article = heading.closest("article");
  if (article === null) {
    throw new Error(`${name} has no article`);
  }
  return article;
};

/** One value or choice in a list. */
export const value = (name: string, inside: HTMLElement) =>
  within(inside).findByRole("listitem", { name });

/** What an element says, without line breaks. */
export const textOf = (element: HTMLElement) => element.textContent.replaceAll(/\s+/gu, " ").trim();

/** The choices that a column offers, with the number of rows that have them. */
export const offered = async (inside: HTMLElement) => {
  const list = await within(inside).findByRole("region", { name: "Choices" });
  return within(list)
    .getAllByRole("listitem")
    .map((item) => textOf(item));
};
