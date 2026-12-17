# Ikazuchi CLI

Lightning-fast code minifier, AST simplifier, and component scanner powered by Rust (`ikazuchi-core`).

## Installation

```bash
npm install -D ikazuchi
```

Create a configuration file in your project root:

```bash
npx ikz init
```

This generates `ikazuchi.config.js` where you can customize output directories, terminal branding/icon, scanner thresholds, and ignored directories.

## Commands

```bash
# Minify HTML, CSS, JS, Vue, Svelte, Astro, JSON files
npx ikz optimize ./src

# Simplify JS/TS AST patterns
npx ikz simplify ./src

# Scan component file line counts
npx ikz components ./src

# View or clear saved processing history
npx ikz history
npx ikz history --clear
```

## Configuration (`ikazuchi.config.js`)

```js
export default {
  branding: {
    showBanner: true,
    label: "IKAZUCHI",
    symbol: "⚡",
    accent: "violet",
    icon: "./node_modules/ikazuchi/assets/ikazuchi-icon.svg",
  },
  output: {
    optimize: "./dist-ikazuchi/optimize",
    simplify: "./dist-ikazuchi/simplify",
    components: "./dist-ikazuchi/reports/components.json",
    mode: "preserve_structure",
  },
  scanner: {
    threshold: 500,
    ignore: ["node_modules", ".git", "dist", "dist-ikazuchi", "target"],
  },
  processing: {
    maxFileSizeMb: 50,
  },
  historyDir: null,
};
```
