The run is finished. Tell the user it is done, summarize the result in a few lines, and list any checks that were skipped or failed.
If the package has `handoff.arguments`, tell the user in one line what will start, then call `unelos_start` with those arguments plus `from` set to this package's `runId`. The workflow's own gate was the approval; do not ask again.
Otherwise, report `handoff.error` if present. Do not start another run.
