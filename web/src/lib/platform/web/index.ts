import { Layer } from "effect";
import { FetchHttpClient } from "effect/http";
import { KeyValueStore } from "effect/persistence";

import type { PlatformLayer } from "../platform.ts";
import { WebBackend } from "./backend.ts";
import { WebDocuments } from "./documents.ts";
import { WebNotifications } from "./notifications.ts";

/** Any browser, including the installed web app. */
export const WebPlatform: PlatformLayer = Layer.mergeAll(
  Layer.provideMerge(WebDocuments, WebBackend),
  WebNotifications,
  FetchHttpClient.layer,
  KeyValueStore.layerStorage(() => localStorage),
);
