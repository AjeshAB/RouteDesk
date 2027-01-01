/** Hands a file that was loaded by code to the browser's downloads. */
export function saveFile(file: Blob, name: string) {
  const url = URL.createObjectURL(file);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  // Later, because some browsers read the address only after the click.
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}
