import { useRegisterSW } from 'virtual:pwa-register/vue';

/** Registers the service worker once, which keeps a copy of the app for offline use. */
export const { needRefresh, updateServiceWorker } = useRegisterSW({
  onRegisteredSW(_url, registration) {
    // An app on the home screen often stays open for days without loading the page again.
    document.addEventListener('visibilitychange', () => {
      // Fails without internet, which does not matter here.
      if (document.visibilityState === 'visible') registration?.update().catch(() => {});
    });
  },
});
