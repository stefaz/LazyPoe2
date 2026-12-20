export async function closeOptionsWindow(
  dismiss: () => void,
  unpin: () => Promise<void>,
  close: () => Promise<void>,
) {
  dismiss();
  await unpin();
  await close();
}
