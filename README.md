# Save Backup

A small app for creating and restoring folder backups.  
Intended to back up relatively small directories (up to 1-2 GB), such as game saves. Each backup is stored as a complete copy ([Why?](#no-lock-in)).

This project was made for my own use, so it's not really intended for general use. But if you find it useful, feel free to use it anyway.  
(Uh, this readme has quite a lot of content for a personal use? Well, I'm so forgetful, so it's all the notes for future myself)

It may also be useful as a reference project for building a desktop app with Tauri v2 + Svelte 5 + SvelteKit + Skeleton.dev (Skeleton UI) v5. You might find examples of:

- Light/dark mode switch (integration between `mode-watcher` and Skeleton.dev)
- Typed tauri commands provided by `tauri-specta`
  - Including `i64` member handiling which is blocked by `specta` by default
  - This app serializes it as a string and convert it to a `BigInt` on TS side
- Skeleton.dev components - Toast, Dialog
- Logging provided by `tracing`

## Features

- Manages profiles. Each profile holds a set of **source**, **backup root** and **restore** directories and some options
- Takes a backup based on a profile - just copies the **source** to `backup_root/{backup name}`. The backup name is generated automatically but you can append a memorable name (it's called a 'save tag' in this app).
- Restores a backup to the **source** path
  - The original **source** is moved to the **restore** directory so you can salvage it later.
    - That said it holds a limited number of source history (currently 5), so it's ideal you take a backup before restoring. Think of the **restore** directory as a fail-safe.
- \* This app has no ability to delete a backup, but works on the current **backup root** content, so you can delete backups manually (via your favorite filer such as Explorer).

### No lock-in

Each backup is just a copy of the source directory.
You might wonder why it's not a diff, which is speed- and space-efficient.

The main reason is that I wanted to avoid lock-in. I just wanted this app to do some tedious copy-directory works for me instead, not make it do something only it can handle. Each backup is just a copy of the source directory. So you can always switch back to do it yourself when you get sick of this app.

Also, as written in the overview, this app is intended to backup game saves, whose size is 1-2GB at most.
Under this condition, the speed and space benefits of the diff are relatively small.

Note that the profiles are not locked in either.
It's a json file - just a text one.
Open the profile directory (you can do that by clicking the folder icon on the main page) and see `profiles.json`.
All the sources and backup roots that you want to remember should be there.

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

## License

MIT
