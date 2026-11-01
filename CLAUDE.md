# CLAUDE.md

This file provides guidance to Claude Code when working in this repository.

## Project Overview

Noto is a local-first Markdown knowledge base for macOS, built with Tauri 2 (Rust) and Vue 3 + TypeScript. It takes inspiration from Obsidian but deliberately avoids a plugin ecosystem and heavy configuration: common knowledge-management features are built in, and notes are plain Markdown files on disk.

The project was forked from Typster (a Typst editor). All Typst-related code, assets, and dependencies have been removed. The current repository is a runnable Markdown skeleton; the Noto feature set is defined in `spec/prd.md`.

## Current State

- Working: Tauri shell, vault/project list, file tree, Markdown editing (Tiptap/ProseMirror), 60s autosave, Cmd/Ctrl+S, word/cursor status bar, window dragging.
- Removed: Typst compile/render/PDF pipeline, Typst config system, Typst fonts, diagnostics, preview page.
- Not yet implemented: backlinks, tags, outline, calendar/daily notes, graph, collections, templates, search/quick open, command palette, Notion-style block shortcuts.

## Architecture

- Frontend: Vue 3 (`<script setup>`), TypeScript, Pinia, PrimeVue. The editor is Tiptap/ProseMirror with `@tiptap/markdown`; Markdown is the persisted format.
- Backend: Rust/Tauri. Only generic filesystem IPC commands remain in `src-tauri/src/cmds/fs.rs`; the frontend also uses `@tauri-apps/plugin-fs` and `plugin-dialog` directly.
- Data contract (target): plain `.md` files; YAML Frontmatter for properties; `[[note]]` links; images/attachments in `assets/`; app config/index in `.noto/`. Disk structure is the source of truth.

Key files:

- `src/components/editor/MarkdownEditor.vue` — live Markdown editor (Tiptap, autosave, file load/save).
- `src/pages/home/Home.vue` — main three-region shell.
- `src/pages/home/Sidebar.vue` — file tree and vault switcher.
- `src/pages/project/Project.vue` — vault list.
- `src/store/store.ts` — Pinia system store (projects, editing path, UI state).
- `src-tauri/src/lib.rs` — Tauri builder and command registration.
- `src-tauri/src/cmds/fs.rs` — filesystem commands.

## Commands

```bash
pnpm install      # install frontend dependencies
pnpm start        # full dev (Vite + Tauri)
pnpm dev          # frontend only
pnpm build        # vue-tsc --noEmit && vite build
pnpm pack         # production package
cd src-tauri && cargo check
```

`cargo check` needs `dist/` from `pnpm build` because of `tauri::generate_context!`.

## Development Rules

- Markdown files are the source of truth; never introduce a private note format or a virtual filesystem.
- Editor choice is Tiptap/ProseMirror. Do not introduce CodeMirror.
- Keep the UI plain and focused: no plugin market, no user scripts, no custom CSS system, no complex theme engine.
- Preserve Markdown fidelity on save. If changing serialization, test round-trips.
- Clipboard behavior is a hard requirement (see `spec/prd.md` 3.2.5): no extra blank lines when copying. Implementation is still pending.
- TypeScript strict; use Vue Composition API and `<script setup>`.
- Do not run `git commit` or `git push` automatically. Leave changes in the working tree until the user asks to commit. Commit one complete feature per commit.

## Reference

- Product requirements: `spec/prd.md`
- README: `README.md`
