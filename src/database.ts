import { invoke } from "@tauri-apps/api/core";

async function create_new_database(path: string): Promise<string | null> {
    try {
        await invoke('new_database', { path: path });
        return null;
    } catch (e) {
        console.error(e);
        return e instanceof Error ? e.message : String(e);
    }
}