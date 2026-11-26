import adapter from '@sveltejs/adapter-static';
import tailwindcss from '@tailwindcss/vite';
import { withPwa } from '@vite-pwa/sveltekit';
import { defineConfig } from 'vite';

// The API server (cargo run -p dennoly-server) listens on 8890 by default.
const api = process.env.DENNOLY_API ?? 'http://127.0.0.1:8890';

export default defineConfig({
	plugins: [
		tailwindcss(),
		...withPwa(
			{
				// Single-page app: the Rust server returns index.html for unknown paths.
				adapter: adapter({ fallback: 'index.html' }),
				alias: { $lib: 'src/lib' },
				// Content-Security-Policy as a <meta> tag, with hashes for SvelteKit's
				// own inline start-up script. Blocks injected scripts, plugins and
				// sending data to other sites. (frame-ancestors comes from the server.)
				csp: {
					mode: 'hash',
					directives: {
						'default-src': ['self'],
						'script-src': ['self'],
						'worker-src': ['self', 'blob:'],
						'style-src': ['self', 'unsafe-inline'],
						'img-src': ['self', 'data:', 'blob:'],
						'media-src': ['self', 'blob:'],
						'font-src': ['self', 'data:'],
						'connect-src': ['self'],
						'frame-src': ['self'],
						'manifest-src': ['self'],
						'object-src': ['none'],
						'base-uri': ['self'],
						'form-action': ['self']
					}
				}
			},
			{
				registerType: 'autoUpdate',
				injectRegister: 'auto',
				manifest: {
					id: '/',
					name: 'Dennoly',
					short_name: 'Dennoly',
					lang: 'en',
					categories: ['finance', 'lifestyle'],
					description: 'Your family money notebook',
					start_url: '/',
					scope: '/',
					display: 'standalone',
					background_color: '#f5f6fa',
					theme_color: '#0369a1',
					icons: [
						{ src: '/icons/icon-192.png', sizes: '192x192', type: 'image/png' },
						{ src: '/icons/icon-512.png', sizes: '512x512', type: 'image/png' },
						{ src: '/icons/maskable-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' }
					],
					// Long-press the app icon.
					shortcuts: [
						{ name: 'Add expense', short_name: 'Expense', url: '/?add=expense', icons: [{ src: '/icons/icon-192.png', sizes: '192x192' }] },
						{ name: 'Shopping lists', short_name: 'Lists', url: '/lists', icons: [{ src: '/icons/icon-192.png', sizes: '192x192' }] }
					]
				},
				kit: { adapterFallback: 'index.html', spa: true },
				generateSW: {
					globPatterns: ['client/**/*.{js,css,ico,png,svg,webmanifest,woff2}'],
					// Latin and Devanagari are what the app shows; other scripts' fonts load if ever needed.
					globIgnores: ['**/*-{cyrillic,cyrillic-ext,greek,greek-ext,vietnamese}-*'],
					// There are no prerendered pages in this single-page app.
					globStrict: false,
					navigateFallbackDenylist: [/^\/api\//],
					// Reads from the API: the network first, the last good answer when
					// there is none, so the app opens and shows recent data offline.
					// Sign-out (and an ended session) deletes this cache.
					runtimeCaching: [
						{
							urlPattern: ({ url, request, sameOrigin }) =>
								sameOrigin &&
								request.method === 'GET' &&
								url.pathname.startsWith('/api/') &&
								// Never keep sign-in answers, downloads (CSV) or database backups.
								!/^\/api\/(auth|export|admin\/backups)\//.test(url.pathname),
							handler: 'NetworkFirst',
							options: {
								cacheName: 'dennoly-api',
								networkTimeoutSeconds: 4,
								expiration: { maxEntries: 400, maxAgeSeconds: 30 * 24 * 3600 },
								cacheableResponse: { statuses: [200] }
							}
						}
					]
				},
				devOptions: { enabled: false }
			}
		)
	],
	server: {
		port: 5290,
		strictPort: true,
		proxy: { '/api': { target: api, changeOrigin: false } }
	}
});
