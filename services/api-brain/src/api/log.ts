// The API's log (ADR 0079): one JSON object per line on a sink (stdout in the service). Nothing
// that proves who someone is reaches it. Requests are logged by method, route, status and time,
// never by their headers, bodies or query strings; fields are plain values, never objects that
// could carry a token along; and every string passes `redact`, which replaces anything shaped
// like a token or a key. The leak test runs the whole flow and searches every line.

/** Where the lines go. */
export type Sink = (line: string) => void;

/** A field's value: a plain value, never an object. */
export type Field = string | number | boolean | null;

/**
 * What a credential looks like: a JWT (an access token), a WorkOS API key or webhook secret, a
 * bearer header, a PKCE verifier or an authorization code as a query parameter.
 */
export const SECRET_PATTERNS: readonly RegExp[] = [
  /eyJ[\w-]{6,}\.[\w-]{6,}\.[\w-]{6,}/g,
  /sk_(?:test|live)_[\w-]+/g,
  /whsec_[\w-]+/g,
  /bearer\s+[^\s"]+/gi,
  /(?:code|code_verifier|refresh_token|access_token)=[^&\s"]+/g,
];

/** `text` with every credential-shaped run replaced. */
export function redact(text: string): string {
  return SECRET_PATTERNS.reduce((t, p) => t.replace(p, "[redacted]"), text);
}

/** The service's log. */
export class Log {
  readonly #sink: Sink;
  readonly #now: () => Date;

  constructor(sink: Sink, now: () => Date = () => new Date()) {
    this.#sink = sink;
    this.#now = now;
  }

  /** A line about something that went as it should. */
  info(event: string, fields: Readonly<Record<string, Field>> = {}): void {
    this.#write("info", event, fields);
  }

  /** A line about something that did not. */
  error(event: string, fields: Readonly<Record<string, Field>> = {}): void {
    this.#write("error", event, fields);
  }

  #write(level: string, event: string, fields: Readonly<Record<string, Field>>): void {
    const line: Record<string, Field> = { t: this.#now().toISOString(), level, event };
    for (const [key, value] of Object.entries(fields)) {
      line[key] = typeof value === "string" ? redact(value) : value;
    }
    this.#sink(JSON.stringify(line));
  }
}

/** The service's own sink: standard output, a line each. */
export function stdout(line: string): void {
  process.stdout.write(`${line}\n`);
}
