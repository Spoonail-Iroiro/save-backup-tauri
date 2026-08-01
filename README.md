# Save Backup

A small personal backup app.

This project was made for my own use, so it's not really intended for general use. But if you find it useful, feel free to use it anyway.

It may also be useful as a reference project for building a desktop app with Tauri + Svelte 5 + SvelteKit + Skeleton.dev (Skeleton UI) v5.  
You might find examples of:

- Light/dark mode switch (integration between mode-watcher and Skeleton.dev)
- Typed tauri commands provided by tauri-specta
  - Including `i64` member handiling which is blocked by specta by default
  - This app serializes it as a string and convert it to a `BigInt` on TS side
- Skeleton.dev components - Toast, Dialog

## Features

- Manages profiles. Each profile holds a set of **source**, **backup root** and **restore** directories and some options
- Takes a backup based on a profile - just copies the **source** to `backup_root/{backup name}`. The backup name is generated automatically but you can append a memorable name (it's called a 'save tag' in this app).
- Restores a backup to the **source** path
  - The original **source** is moved to the **restore** directory so you can salvage it.
    - That said it holds a limited amount of source history, so it's ideal you take a backup before restoring. Think of the **restore** directory as a fail-safe.
- \* This app has no ability to delete a backup, but works on the current **backup root** state, so you can delete backups manually (via your favorite filer such as Explorer).

## License

MIT

## Development

```sh
npm install
npm run dev:app
```

## Build

```sh
npm run tauri build
```

After this command, the installer (no admin required) can be found at:

```text
src-tauri/target/release/bundle/nsis
```
