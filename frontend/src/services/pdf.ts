// The legacy build also runs in older Safari versions.
import { getDocument, GlobalWorkerOptions } from 'pdfjs-dist/legacy/build/pdf.mjs';
import workerUrl from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url';
import type { TextFragment } from './wasm';

GlobalWorkerOptions.workerSrc = workerUrl;

/** Reads the text and its positions. The file never leaves the browser. */
export async function readPdf(file: File): Promise<TextFragment[]> {
  const task = getDocument({ data: new Uint8Array(await file.arrayBuffer()) });

  try {
    const pdf = await task.promise;
    if (pdf.numPages !== 1) {
      throw new Error(`Expected a PDF with one page, but it has ${pdf.numPages}.`);
    }

    const page = await pdf.getPage(1);
    const viewport = page.getViewport({ scale: 1 });
    const { items } = await page.getTextContent();

    return items.flatMap((item) => {
      if (!('str' in item)) return [];
      // Some PDFs store the page sideways, so use the positions as displayed.
      const [x, top] = viewport.convertToViewportPoint(item.transform[4], item.transform[5]);
      // The parser expects y to grow upwards.
      return [{ text: item.str, x, y: viewport.height - top, width: item.width }];
    });
  } finally {
    await task.destroy();
  }
}
