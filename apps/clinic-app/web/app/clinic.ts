import { invoke } from "@tauri-apps/api/core";
import type { Command, Reply, Request } from "../../src-tauri/clinic.generated";

export type { Command, Reply, Request };

/** Native desktop only. Map stable rejection codes through the Persian catalog. */
export function clinic(command: Command): Promise<Reply> {
  return invoke<Reply>("clinic", { payload: JSON.stringify(command) });
}

export function runClinic(request: Request): Promise<Reply> {
  return clinic({ action: "run", request });
}
