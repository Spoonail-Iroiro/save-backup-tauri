<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';

	let name = $state('');
	let greetMsg = $state('');

	async function greet(event: Event) {
		event.preventDefault();
		// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
		greetMsg = await invoke('greet', { name });
	}
</script>

<main class="flex flex-col items-center gap-4">
	<h1>Welcome to Tauri + Svelte</h1>

	<form class="flex flex-row gap-2" onsubmit={greet}>
		<input class="input" placeholder="Enter a name..." bind:value={name} />
		<button class="btn preset-outlined-surface-500" type="submit">Greet</button>
	</form>
	<p>{greetMsg}</p>
</main>

<style>
</style>
