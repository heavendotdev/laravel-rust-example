import { Form, usePoll } from '@inertiajs/react';
import { useEffect } from 'react';

interface SiteCheck {
    id: number;
    url: string;
    status_code: number | null;
    response_ms: number | null;
    error: string | null;
    checked_at: string | null;
    created_at: string;
}

interface Props {
    checks: SiteCheck[];
}

export default function Index({ checks }: Props) {
    const waiting = checks.some((check) => check.checked_at === null);
    const { start, stop } = usePoll(1500, { only: ['checks'] }, { autoStart: false, keepAlive: false });

    // A check added after the page loaded waits too, so start and stop with it.
    useEffect(() => {
        if (waiting) {
            start();
        } else {
            stop();
        }
    }, [waiting, start, stop]);

    return (
        <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-8 px-6 py-16 text-zinc-800">
            <header className="flex flex-col gap-2">
                <h1 className="text-3xl font-semibold">Site checks</h1>
                <p className="text-zinc-500">
                    Enter an HTTPS address. A queued job on the worker fetches it and records the status code and
                    response time.
                </p>
            </header>

            <Form action="/checks" method="post" resetOnSuccess className="flex flex-col gap-2">
                {({ errors, processing }) => (
                    <>
                        <div className="flex gap-2">
                            <input
                                name="url"
                                type="text"
                                placeholder="https://example.com"
                                className="grow rounded-md border border-zinc-300 px-3 py-2 focus:border-zinc-500 focus:outline-none"
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-zinc-900 px-4 py-2 font-medium text-white disabled:opacity-50"
                            >
                                Check
                            </button>
                        </div>
                        {errors.url && <p className="text-sm text-red-600">{errors.url}</p>}
                    </>
                )}
            </Form>

            <table className="w-full text-left text-sm">
                <thead className="border-b border-zinc-200 text-zinc-500">
                    <tr>
                        <th className="py-2 font-medium">Address</th>
                        <th className="py-2 font-medium">Status</th>
                        <th className="py-2 text-right font-medium">Time</th>
                    </tr>
                </thead>
                <tbody>
                    {checks.map((check) => (
                        <tr key={check.id} className="border-b border-zinc-100">
                            <td className="max-w-md truncate py-2">{check.url}</td>
                            <td className="py-2">
                                <Status check={check} />
                            </td>
                            <td className="py-2 text-right tabular-nums">
                                {check.response_ms === null ? '' : `${check.response_ms} ms`}
                            </td>
                        </tr>
                    ))}
                    {checks.length === 0 && (
                        <tr>
                            <td colSpan={3} className="py-6 text-center text-zinc-400">
                                No checks yet.
                            </td>
                        </tr>
                    )}
                </tbody>
            </table>
        </main>
    );
}

function Status({ check }: { check: SiteCheck }) {
    if (check.checked_at === null) {
        return <span className="text-zinc-400">Waiting for the worker…</span>;
    }

    if (check.error !== null) {
        return (
            <span className="text-red-600" title={check.error}>
                Failed
            </span>
        );
    }

    const ok = check.status_code !== null && check.status_code < 400;

    return <span className={ok ? 'text-green-700' : 'text-amber-700'}>{check.status_code}</span>;
}
