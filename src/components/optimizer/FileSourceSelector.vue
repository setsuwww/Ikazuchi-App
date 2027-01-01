<script setup>
import { ref } from "vue";
import { Files, FolderOpen, LoaderCircle } from "lucide-vue-next";
import { pickFiles, pickFolder } from "../../lib/tauri/file-picker";
import { scanLocalFolder } from "../../lib/tauri/commands";

const emit = defineEmits(["selected", "error"]);

const scanning = ref(false);

async function selectFiles() {
    try {
        const selected = await pickFiles();

        if (!selected?.length) return;

        emit("selected", {
            paths: selected,
            sourceRoot: null,
        });
    } catch (error) {
        emit("error", error);
    }
}

async function selectFolder() {
    if (scanning.value) return;

    try {
        const folder = await pickFolder();

        if (!folder) return;

        scanning.value = true;

        const paths = await scanLocalFolder(folder);

        emit("selected", {
            paths,
            sourceRoot: folder,
        });
    } catch (error) {
        emit("error", error);
    } finally {
        scanning.value = false;
    }
}
</script>

<template>
    <section class="rounded-xl border border-neutral-200 bg-white p-5">
        <div class="mb-4">
            <h2 class="text-sm font-semibold text-neutral-900">
                Select Source
            </h2>

            <p class="mt-1 text-xs text-neutral-500">
                Choose individual files or scan an entire folder.
            </p>
        </div>

        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <button
                type="button"
                :disabled="scanning"
                @click="selectFiles"
                class="flex items-center gap-3 rounded-lg border border-neutral-200 p-4 text-left transition hover:border-violet-300 hover:bg-violet-50/40 disabled:cursor-not-allowed disabled:opacity-50"
            >
                <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-neutral-100 text-neutral-600">
                    <Files :size="19" />
                </div>

                <div>
                    <p class="text-sm font-medium text-neutral-800">
                        Select Files
                    </p>

                    <p class="mt-1 text-xs text-neutral-500">
                        Choose multiple files
                    </p>
                </div>
            </button>

            <button
                type="button"
                :disabled="scanning"
                @click="selectFolder"
                class="flex items-center gap-3 rounded-lg border border-neutral-200 p-4 text-left transition hover:border-violet-300 hover:bg-violet-50/40 disabled:cursor-not-allowed disabled:opacity-50"
            >
                <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-neutral-100 text-neutral-600">
                    <LoaderCircle
                        v-if="scanning"
                        :size="19"
                        class="animate-spin"
                    />

                    <FolderOpen
                        v-else
                        :size="19"
                    />
                </div>

                <div>
                    <p class="text-sm font-medium text-neutral-800">
                        Select Folder
                    </p>

                    <p class="mt-1 text-xs text-neutral-500">
                        {{ scanning ? "Scanning files..." : "Scan recursively" }}
                    </p>
                </div>
            </button>
        </div>
    </section>
</template>
