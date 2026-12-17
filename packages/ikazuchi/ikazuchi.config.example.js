// ikazuchi.config.js
export default {
  // Pengaturan ikon & tampilan CLI di terminal
  branding: {
    showBanner: true,
    label: "IKAZUCHI",
    symbol: "⚡",
    accent: "violet", // "violet" | "amber" | "cyan" | "emerald"
    icon: "./node_modules/ikazuchi/assets/ikazuchi-icon.svg",
  },

  // Lokasi output setelah menjalankan `npx ikz optimize`, `simplify`, atau `components`
  output: {
    optimize: "./dist-ikazuchi/optimize",
    simplify: "./dist-ikazuchi/simplify",
    components: "./dist-ikazuchi/reports/components.json",
    mode: "preserve_structure", // "preserve_structure" | "directory" | "overwrite_source"
  },

  // Pengaturan component scanner & folder yang diabaikan
  scanner: {
    threshold: 500,
    ignore: ["node_modules", ".git", "dist", "dist-ikazuchi", "target"],
  },

  // Batas maksimal ukuran file (MB)
  processing: {
    maxFileSizeMb: 50,
  },

  // Opsional: path folder custom untuk menyimpan history.json (null = default OS)
  historyDir: null,
};
