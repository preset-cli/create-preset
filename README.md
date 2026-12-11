<p align="center">
  <img
    width="400"
    src="https://cdn.jsdelivr.net/gh/preset-cli/assets/create-preset/create-preset.svg"
    alt="create-preset"
  />
</p>

<h1 align="center">create-preset</h1>

<p align="center">
  Create projects with official generators and declarative JSON presets.
</p>

<p align="center">
  <a href="https://www.npmjs.com/package/create-preset" target="__blank">
    <img src="https://img.shields.io/npm/v/create-preset?color=10b981&label=npm" alt="npm version" />
  </a>
  <a href="https://www.npmjs.com/package/create-preset" target="__blank">
    <img src="https://img.shields.io/npm/dm/create-preset?color=10b981&label=downloads" alt="npm downloads" />
  </a>
  <a href="https://preset.js.org/guide/getting-started" target="__blank">
    <img src="https://img.shields.io/static/v1?label=&message=docs%20%26%20demos&color=10b981" alt="documentation" />
  </a>
  <a href="https://github.com/preset-cli/create-preset" target="__blank">
    <img alt="GitHub stars" src="https://img.shields.io/github/stars/preset-cli/create-preset?style=social" />
  </a>
</p>

English | [简体中文](https://preset.js.org/zh/)

## Quick start

With Node.js and npm installed, run:

```bash
npm create preset
```

Choose a project directory, a technology stack, and a starter. For an official
starter such as Vue or Vite, its generator then walks you through the remaining
options and creates the project. Presets that clone a repository also need Git.

For repeated use, install the CLI globally and run `preset` to open the same menu:

```bash
npm install --global create-preset
preset
```

To see the available starters or create a Vite project in `my-app` directly:

```bash
preset --list
preset init my-app --from vite
```

## Documentation

See the [official guide](https://preset.js.org/guide/getting-started) for private presets,
JSON configuration, and applying a preset to an existing project.

## License

MIT License © 2022 [chengpeiquan](https://github.com/chengpeiquan)
