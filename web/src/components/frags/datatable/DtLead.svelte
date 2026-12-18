<script lang="ts">
	import { page } from '$app/state';
	import type { ResponseEntry } from '#lib/types/ResponseEntry.js';
	import {
		hexify,
		isCambiaError,
		isCambiaResponse,
		nonNullAssert,
		removeRoute
	} from '#lib/utils.js';
	import InfoOverview from '../../InfoOverview.svelte';

	interface Props {
		res: ResponseEntry;
	}

	let { res }: Props = $props();
</script>

<div class="flex flex-col pl-4 gap-4 pb-4">
	{#if res.status === 'queued'}
		<div class="flex flex-col gap-2">
			<span class="font-mono text-xs text-ellipsis line-clamp-1">{res.filename}</span>
			<div class="placeholder"></div>
		</div>
	{:else if res.content && isCambiaResponse(res.content) && res.status === 'processed'}
		{@const content = nonNullAssert(res.content)}
		<a
			class="font-mono text-xs text-ellipsis line-clamp-1"
			href="{removeRoute(location.pathname, page.route.id)}/log?id={hexify(content.id)}"
			>{res.filename}</a
		>
		<InfoOverview parsedLogs={content.parsed} evalCombined={content.ops_evaluation} />
	{:else if res.content && isCambiaError(res.content) && res.status === 'errored'}
		<div class="flex flex-col gap-2">
			<span class="font-mono text-xs text-ellipsis line-clamp-1">{res.filename}</span>
			<span class="text-sm text-error-400">{res.content.message}</span>
		</div>
	{/if}
</div>
