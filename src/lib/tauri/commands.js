import { invoke } from "@tauri-apps/api/core";

export async function getAppInfo() {
  return await invoke("get_app_info");
}

export async function optimizeLocalFile(path, maxSizeMb = 50) {
  return await invoke("optimize_local_file", { path, maxSizeMb });
}
