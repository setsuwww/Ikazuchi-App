export const OUTPUT_MODES = {
    DIRECTORY: "directory",
    PRESERVE_STRUCTURE: "preserve_structure",
    OVERWRITE_SOURCE: "overwrite_source",
};

export const OUTPUT_MODE_OPTIONS = [
    {
        value: OUTPUT_MODES.DIRECTORY,
        label: "Output Directory",
        description: "Simpan hasil optimasi ke folder tujuan.",
    },
    {
        value: OUTPUT_MODES.PRESERVE_STRUCTURE,
        label: "Preserve Structure",
        description: "Pertahankan struktur folder sumber.",
    },
    {
        value: OUTPUT_MODES.OVERWRITE_SOURCE,
        label: "Overwrite Source",
        description: "Timpa file sumber dengan hasil optimasi.",
    },
];

export const DEFAULT_MINIFY_SETTINGS = {
    maxSizeMb: 50,
    outputMode: OUTPUT_MODES.DIRECTORY,
};

export const SUPPORTED_FORMATS = [
    "html",
    "htm",
    "css",
    "js",
    "mjs",
    "cjs",
    "json",
    "txt",
    "ts",
    "tsx",
    "jsx",
    "vue",
    "astro",
    "svelte",
];

export const MINIFY_PROGRESS_EVENT = "batch-optimization-progress";
