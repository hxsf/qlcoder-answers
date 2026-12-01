const { setTimeout: delay } = require("node:timers/promises");

async function main() {
    const rounds = Number(process.argv[2] ?? 4);
    if (!Number.isSafeInteger(rounds) || rounds < 1) {
        throw new Error("轮数必须是正整数");
    }
    for (let round = 0; round < rounds; round++) {
        for (let page = 1; page <= 10; page++) {
            if (round || page > 1) await delay(6000);
            const observed = new Date().toISOString();
            try {
                const response = await fetch(`https://qlcoder.app/train/spider3/${page}`, {
                    signal: AbortSignal.timeout(15000),
                });
                if (!response.ok) {
                    console.error(observed, page, response.status);
                    if (response.status === 429) return;
                    continue;
                }
                const value = (await response.text()).trim();
                const serverTime = response.headers.get("date");
                const timestamp = serverTime ? new Date(serverTime).toISOString() : observed;
                const number = value.match(/^(\d+)、/u);
                console.log(timestamp, page, number ? number[1] : value);
            } catch (err) {
                console.error(observed, page, err.message);
            }
        }
    }
}

main().catch(error => { console.error(error.message); process.exitCode = 1; });
