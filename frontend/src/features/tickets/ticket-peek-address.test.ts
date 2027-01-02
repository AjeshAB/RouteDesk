import { afterEach, beforeEach, expect, test, vi } from "vitest";

import {
  closeTicketPeek,
  forgetTicketPeek,
  openTicketPeek,
} from "./ticket-peek-address";

/** A browser window with only an address and a history. */
function fakeWindow(search: string) {
  const location = { pathname: "/operations/tickets", search };
  const move = (_: unknown, __: string, url: string) => {
    location.search = url.startsWith("?") ? url : "";
  };
  return {
    location,
    addEventListener: () => {},
    removeEventListener: () => {},
    history: {
      pushState: vi.fn(move),
      replaceState: vi.fn(move),
      back: vi.fn(),
    },
  };
}

let page: ReturnType<typeof fakeWindow>;

beforeEach(() => {
  page = fakeWindow("?view=mine");
  vi.stubGlobal("window", page);
  forgetTicketPeek();
});

afterEach(() => vi.unstubAllGlobals());

test("opening a ticket adds it to the address as a step back", () => {
  openTicketPeek("t1");
  expect(page.history.pushState).toHaveBeenCalledOnce();
  expect(page.location.search).toBe("?view=mine&ticket=t1");
});

test("the next ticket takes the place of the open one", () => {
  openTicketPeek("t1");
  page.location.search += "&ticket-tab=files";
  openTicketPeek("t2");
  expect(page.history.pushState).toHaveBeenCalledOnce();
  expect(page.location.search).toBe("?view=mine&ticket=t2");
});

test("closing a ticket opened here goes back that step", () => {
  openTicketPeek("t1");
  closeTicketPeek();
  expect(page.history.back).toHaveBeenCalledOnce();
});

test("closing a shared address removes the ticket and keeps the rest", () => {
  page.location.search = "?view=mine&ticket=t1&ticket-tab=files";
  closeTicketPeek();
  expect(page.history.back).not.toHaveBeenCalled();
  expect(page.location.search).toBe("?view=mine");
});
