# API docs generator (NFR-13, T-012)

Builds HTML API docs from the doc comments in `src/`.

The app is built with TypeScript 7, which TypeDoc does not support yet. This folder has its own `package.json` with TypeDoc and TypeScript 6, used only to read the source for docs. It never touches the app build. TypeScript 7 is a faster rewrite of TypeScript 6 with the same language, so TypeScript 6 reads our code the same way.

When TypeDoc supports TypeScript 7, move `typedoc` into the root `package.json` and delete this folder.

```sh
npm run docs    # from the repo root; output goes to api-docs/
```
