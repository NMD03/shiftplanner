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

    const { items } = await (await pdf.getPage(1)).getTextContent();
    return items.flatMap((item) =>
      'str' in item
        ? [{ text: item.str, x: item.transform[4], y: item.transform[5], width: item.width }]
        : [],
    );
  } finally {
    await task.destroy();
  }
}
