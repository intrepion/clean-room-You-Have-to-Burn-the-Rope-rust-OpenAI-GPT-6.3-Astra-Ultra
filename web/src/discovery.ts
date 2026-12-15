export async function online(base: string): Promise<boolean> {
  try {
    const response = await fetch(
      base.replace(/\/$/, "") + "/bellwake.v1.GameService/GetCapabilities",
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Connect-Protocol-Version": "1",
        },
        body: "{}",
        signal: AbortSignal.timeout(3000),
        redirect: "error",
        credentials: "omit",
      },
    );
    if (!response.ok || !response.body) return false;
    const reader = response.body.getReader();
    const data = new Uint8Array(4096);
    let offset = 0;
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      if (offset + value.length > data.length) {
        await reader.cancel();
        return false;
      }
      data.set(value, offset);
      offset += value.length;
    }
    const body = new TextDecoder().decode(data.subarray(0, offset));
    return JSON.parse(body).apiVersion === 1;
  } catch {
    return false;
  }
}
