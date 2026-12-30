import { isPhoneOrTablet } from './shortcuts';

/** Lets the user save a file: through the share sheet on an iPhone or iPad, otherwise as a download. */
export async function saveFile(file: File): Promise<void> {
  // Downloads are unreliable in a page opened from the iPhone's home screen.
  if (isPhoneOrTablet && navigator.canShare?.({ files: [file] })) {
    try {
      await navigator.share({ files: [file] });
    } catch (e) {
      // The user closed the share sheet.
      if (!(e instanceof DOMException && e.name === 'AbortError')) throw e;
    }
    return;
  }

  const link = document.createElement('a');
  link.href = URL.createObjectURL(file);
  link.download = file.name;
  link.click();
  // Not immediately: the browser may still be reading the file.
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}
