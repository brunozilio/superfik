# Plugin artwork

Bundled from the services' own HTML heads, web manifests, brand pages or
official repositories. `sources.json` records the exact asset URL, discovery
page, original resolution and SHA-256. Marks are trademarks of their owners
and are used only to identify the connected service.

Refresh with `uv run scripts/fetch_plugin_icons.py`. Review the results before
shipping: site assets and content-hashed URLs can change. The script validates
all downloads before writing and rejects raster assets below 144 px. No
external requests are made by the app.

SVG artwork stays vector. Raster artwork is converted losslessly to PNG and
embedded in an SVG container for the existing renderer, without upscaling.
Square viewports preserve aspect ratios. Context7 uses the mark at the left
of its official wordmark; Sentry and Intercom use inline SVGs from their own
pages. The light background provides contrast for black marks in either theme.

Claude's manifest currently returns an HTTP 403 to automated requests; its
app icon is downloaded directly from `claude.ai/images/claude_app_icon.png`.
Anthropic's API uses Anthropic's own mark, separately from Claude. OpenAI and
ChatGPT use the official knot published by ChatGPT.

The older Simple Icons and Lobe Icons licence files are retained as historical
attribution; the refreshed artwork is sourced directly from its owners.
