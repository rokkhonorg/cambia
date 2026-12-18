<script lang="ts">
	import type { ResponseEntry } from '#lib/types/ResponseEntry.js';
	import { getScoreVariant, isCambiaResponse } from '#lib/utils.js';

	interface Props {
		res: ResponseEntry;
	}

	let { res }: Props = $props();
	let score = $derived(
		res.content && isCambiaResponse(res.content) && res.status === 'processed'
			? res.content!.ops_evaluation.combined_score
			: null
	);
</script>

<div
	class="flex chip {score === null
		? 'preset-tonal-surface'
		: getScoreVariant(score)} rounded-full pointer-events-none"
>
	{score ?? 'N/A'}
</div>
