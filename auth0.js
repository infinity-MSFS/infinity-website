import { Auth0Client } from "/vendor/auth0-spa-js.production.esm.js";

let client = null;

async function snapshot() {
	if (!client || !(await client.isAuthenticated())) return null;
	try {
		await client.getTokenSilently();
	} catch (err) {
		console.warn("[auth] silent token check failed, clearing session", err);
		await client.logout({ openUrl: false });
		return null;
	}
	const user = await client.getUser();
	return user ? JSON.stringify(user) : null;
}

export async function init(domain, clientId, audience) {
	if (!domain || !clientId) {
		console.warn("[auth] no Auth0 config; running signed out");
		return null;
	}
	if (!client) {
		client = new Auth0Client({
			domain,
			clientId,
			authorizationParams: {
				redirect_uri: window.location.origin,
				audience,
				scope: "openid profile email offline_access",
			},
			cacheLocation: "localstorage",
			useRefreshTokens: true,
			useRefreshTokensFallback: true,
		});
	}

	const params = new URLSearchParams(window.location.search);
	if (params.has("code") && params.has("state")) {
		let returnTo = null;
		try {
			const result = await client.handleRedirectCallback();
			returnTo = localPath(result?.appState?.returnTo);
		} catch (err) {
			console.error("[auth] redirect callback failed", err);
		} finally {
			const clean = window.location.pathname + window.location.hash;
			window.history.replaceState({}, document.title, clean);
		}
		// Auth0 always sends the browser back to the site root. A page that asked
		// to be returned to (the activation page, `/claim?token=…`) is loaded
		// afresh: the router has already started on the root by now.
		if (returnTo) {
			window.location.replace(returnTo);
			return await new Promise(() => {});
		}
	}

	return await snapshot();
}

// A path on this site, or null: where sign-in returns to is never another origin.
function localPath(path) {
	return typeof path === "string" && path.startsWith("/") && !path.startsWith("//")
		? path
		: null;
}

// `returnTo`: a path on this site to come back to, kept in the browser (Auth0
// never sees it). `mode`: "signup" opens on the sign-up form; "switch" asks for
// credentials even with a session, so a different account can be chosen.
export async function login(returnTo, mode) {
	if (!client) return;
	const authorizationParams = { redirect_uri: window.location.origin };
	if (mode === "signup") authorizationParams.screen_hint = "signup";
	if (mode === "switch") authorizationParams.prompt = "login";
	await client.loginWithRedirect({
		appState: localPath(returnTo) ? { returnTo } : undefined,
		authorizationParams,
	});
}

export async function logout() {
	if (!client) return;
	await client.logout({ logoutParams: { returnTo: window.location.origin } });
}

export async function token(force) {
	if (!client) return null;
	try {
		return await client.getTokenSilently(
			force ? { cacheMode: "off" } : undefined,
		);
	} catch (err) {
		console.warn("[auth] token renewal failed", err);
		return null;
	}
}

const DEVICE_KEY = "infinity.device";

// A random id for this browser, sent to the worker as `x-device-id` on signed-in
// requests. It only exists so a suspended account can't carry on under a new
// one from the same browser (see the Privacy Policy, "Fraud prevention").
// Returns "" when storage is unavailable; the worker treats that as no id.
export function deviceId() {
	try {
		let id = localStorage.getItem(DEVICE_KEY);
		if (!id || !/^[A-Za-z0-9_-]{16,64}$/.test(id)) {
			id = crypto.randomUUID();
			localStorage.setItem(DEVICE_KEY, id);
		}
		return id;
	} catch {
		return "";
	}
}

export async function refresh() {
	return await snapshot();
}
