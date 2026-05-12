import {
  CheckCircle,
  Clock,
  Search,
  BarChart2,
  Radio,
  Layers,
  ExternalLink,
  ChevronRight,
  Zap,
  Terminal,
} from "lucide-react";

const features = [
  {
    icon: CheckCircle,
    title: "Transaction Verification",
    desc: "Confirm sender, receiver, amount, and success state on-chain. No manual Horizon parsing.",
    code: `verify_transaction(&client, &from, &to, amount)`,
  },
  {
    icon: Clock,
    title: "Real-Time Monitoring",
    desc: "Poll the blockchain until the expected payment arrives or a timeout occurs.",
    code: `wait_for_transaction(&client, &from, &to, amount, 60)`,
  },
  {
    icon: Search,
    title: "Time-Range Queries",
    desc: "Retrieve historical payments filtered by custom time windows for audits and accounting.",
    code: `get_payments_for_receiver_in_time_range(...)`,
  },
  {
    icon: BarChart2,
    title: "Latest Transactions",
    desc: "Fetch recent activity for any Stellar account — perfect for dashboards and wallet feeds.",
    code: `get_latest_transactions_for_account(&client, &addr)`,
  },
  {
    icon: Radio,
    title: "Transaction Scanner",
    desc: "Continuously watch accounts with cursor tracking, retry logic, and duplicate prevention.",
    code: `TransactionScanner::new(&client, &addr).start()`,
  },
  {
    icon: Layers,
    title: "Rich Metadata",
    desc: "Structured objects with hash, ledger, timestamp, asset info, fees, and XLM/stroop values.",
    code: `details.signature | .amount_xlm | .ledger | .fee`,
  },
];

const roadmap = [
  {
    phase: "Now",
    color: "emerald",
    items: ["Rust SDK", "CLI tool", "Verification engine", "Query layer", "Transaction scanner"],
  },
  {
    phase: "Next",
    color: "violet",
    items: ["Analytics dashboard", "Indexed transaction storage", "Webhook infrastructure"],
  },
  {
    phase: "Future",
    color: "cyan",
    items: ["AI fraud detection", "Predictive analytics", "Natural-language queries", "Multi-asset support"],
  },
];

const cliExamples = [
  { label: "Verify a payment", cmd: "txsure verify --from <SENDER> --to <RECEIVER> --amount 100" },
  { label: "Wait for a payment", cmd: "txsure wait --from <SENDER> --to <RECEIVER> --amount 100 --timeout 60" },
  { label: "JSON output", cmd: "txsure verify --json" },
  { label: "Custom Horizon endpoint", cmd: "txsure --horizon-url https://horizon.stellar.org" },
];

const archLayers = [
  {
    layer: "SDK Layer",
    color: "violet",
    items: ["StellarClient", "Verification Engine", "Query Engine", "Transaction Scanner", "Metadata Extractor"],
  },
  {
    layer: "CLI Layer",
    color: "cyan",
    items: ["verify command", "wait command", "query commands", "JSON output mode"],
  },
  {
    layer: "Infrastructure",
    color: "emerald",
    items: ["Horizon RPC integration", "Retry handling", "Transaction parsing", "Cursor tracking"],
  },
];

const colorMap: Record<string, string> = {
  violet: "border-violet-500/20 bg-violet-500/5 text-violet-400 bg-violet-400",
  cyan: "border-cyan-500/20 bg-cyan-500/5 text-cyan-400 bg-cyan-400/50",
  emerald: "border-emerald-500/20 bg-emerald-500/5 text-emerald-400 bg-emerald-400",
};

export default function Home() {
  return (
    <main className="bg-[#0a0a0f] text-white min-h-screen font-sans">
      {/* Nav */}
      <nav className="fixed top-0 inset-x-0 z-50 border-b border-white/5 bg-[#0a0a0f]/80 backdrop-blur-md">
        <div className="max-w-6xl mx-auto px-6 h-14 flex items-center justify-between">
          <span className="font-mono font-bold text-lg tracking-tight text-white">
            TX<span className="text-violet-400">Sure</span>
          </span>
          <div className="flex items-center gap-6 text-sm text-white/50">
            <a href="#features" className="hover:text-white transition-colors">Features</a>
            <a href="#cli" className="hover:text-white transition-colors">CLI</a>
            <a href="#roadmap" className="hover:text-white transition-colors">Roadmap</a>
            <a
              href="https://github.com"
              className="flex items-center gap-1.5 px-3 py-1.5 rounded-md bg-violet-600 hover:bg-violet-500 text-white text-xs font-medium transition-colors"
            >
              <ExternalLink size={13} />
              GitHub
            </a>
          </div>
        </div>
      </nav>

      {/* Hero */}
      <section className="pt-40 pb-28 px-6 text-center relative overflow-hidden">
        <div className="absolute inset-0 -z-10 flex items-center justify-center">
          <div className="w-[600px] h-[600px] rounded-full bg-violet-700/20 blur-[120px]" />
        </div>

        <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-violet-500/30 bg-violet-500/10 text-violet-300 text-xs font-medium mb-6">
          <Zap size={11} className="fill-violet-400 text-violet-400" />
          Built for the Stellar Ecosystem
        </div>

        <h1 className="text-5xl sm:text-6xl font-bold tracking-tight leading-tight max-w-3xl mx-auto">
          Intelligent Payment{" "}
          <span className="text-transparent bg-clip-text bg-gradient-to-r from-violet-400 to-cyan-400">
            Verification
          </span>{" "}
          for Stellar
        </h1>

        <p className="mt-6 text-lg text-white/50 max-w-xl mx-auto leading-relaxed">
          TXSure is a Rust SDK and CLI that lets you verify, monitor, and query Stellar blockchain
          payments — without touching raw Horizon responses.
        </p>

        <div className="mt-10 flex flex-wrap items-center justify-center gap-4">
          <a
            href="#features"
            className="px-6 py-3 rounded-lg bg-violet-600 hover:bg-violet-500 text-white font-medium transition-colors"
          >
            Explore Features
          </a>
          <a
            href="#cli"
            className="flex items-center gap-1.5 px-6 py-3 rounded-lg border border-white/10 hover:border-white/20 text-white/70 hover:text-white font-medium transition-colors"
          >
            View CLI <ChevronRight size={15} />
          </a>
        </div>

        {/* hero code snippet */}
        <div className="mt-16 max-w-lg mx-auto text-left rounded-xl border border-white/10 bg-white/5 overflow-hidden">
          <div className="flex items-center gap-1.5 px-4 py-3 border-b border-white/10">
            <span className="w-3 h-3 rounded-full bg-red-500/70" />
            <span className="w-3 h-3 rounded-full bg-yellow-500/70" />
            <span className="w-3 h-3 rounded-full bg-green-500/70" />
            <span className="ml-2 text-xs text-white/30 font-mono">main.rs</span>
          </div>
          <pre className="p-5 text-sm font-mono text-white/70 leading-relaxed overflow-x-auto">
{`let client = StellarClient::new(HORIZON_URL);

let result = verify_transaction(
    &client, &sender, &receiver, 100.0
).await?;

match result {
    Some(tx) => println!("verified: {}", tx.signature),
    None     => println!("not found"),
}`}
          </pre>
        </div>
      </section>

      {/* Stats bar */}
      <div className="border-y border-white/5 bg-white/[0.02]">
        <div className="max-w-6xl mx-auto px-6 py-8 grid grid-cols-2 sm:grid-cols-4 gap-6 text-center">
          {[
            ["3–5s", "Stellar settlement"],
            ["6", "Core SDK functions"],
            ["Rust", "Zero-cost abstractions"],
            ["Horizon", "Direct RPC integration"],
          ].map(([val, label]) => (
            <div key={label}>
              <div className="text-2xl font-bold text-violet-400">{val}</div>
              <div className="text-sm text-white/40 mt-1">{label}</div>
            </div>
          ))}
        </div>
      </div>

      {/* Features */}
      <section id="features" className="py-24 px-6">
        <div className="max-w-6xl mx-auto">
          <div className="text-center mb-14">
            <h2 className="text-3xl font-bold">Everything you need to build on Stellar</h2>
            <p className="mt-3 text-white/40 max-w-md mx-auto">
              Six production-ready primitives that replace hundreds of lines of custom Horizon logic.
            </p>
          </div>

          <div className="grid sm:grid-cols-2 lg:grid-cols-3 gap-5">
            {features.map((f) => {
              const Icon = f.icon;
              return (
                <div
                  key={f.title}
                  className="rounded-xl border border-white/8 bg-white/[0.03] p-6 hover:border-violet-500/30 hover:bg-violet-500/5 transition-all"
                >
                  <Icon size={20} className="text-violet-400 mb-3" />
                  <h3 className="font-semibold text-white mb-2">{f.title}</h3>
                  <p className="text-sm text-white/40 leading-relaxed mb-4">{f.desc}</p>
                  <code className="text-xs font-mono text-violet-300/70 bg-violet-500/10 px-2 py-1 rounded break-all">
                    {f.code}
                  </code>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* CLI */}
      <section id="cli" className="py-24 px-6 bg-white/[0.02] border-y border-white/5">
        <div className="max-w-4xl mx-auto">
          <div className="text-center mb-14">
            <h2 className="text-3xl font-bold">Powerful CLI out of the box</h2>
            <p className="mt-3 text-white/40">Verify and monitor payments directly from your terminal.</p>
          </div>

          <div className="space-y-4">
            {cliExamples.map((ex) => (
              <div key={ex.label} className="rounded-xl border border-white/8 bg-[#0d0d14] overflow-hidden">
                <div className="flex items-center gap-2 px-4 py-2 border-b border-white/5 text-xs text-white/30 font-mono">
                  <Terminal size={11} />
                  {ex.label}
                </div>
                <pre className="px-5 py-4 text-sm font-mono text-cyan-300/80 overflow-x-auto">
                  <span className="text-white/30 select-none">$ </span>{ex.cmd}
                </pre>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Architecture */}
      <section className="py-24 px-6">
        <div className="max-w-4xl mx-auto">
          <div className="text-center mb-14">
            <h2 className="text-3xl font-bold">Clean layered architecture</h2>
            <p className="mt-3 text-white/40">Modular Rust crates with clear separation of concerns.</p>
          </div>

          <div className="grid sm:grid-cols-3 gap-4">
            {archLayers.map((block) => {
              const [border, bg, text] = colorMap[block.color].split(" ");
              return (
                <div key={block.layer} className={`rounded-xl border p-5 ${border} ${bg}`}>
                  <div className={`text-xs font-semibold uppercase tracking-widest mb-4 ${text}`}>
                    {block.layer}
                  </div>
                  <ul className="space-y-2">
                    {block.items.map((item) => (
                      <li key={item} className="text-sm text-white/50 flex items-center gap-2">
                        <span className="w-1 h-1 rounded-full bg-white/20 flex-shrink-0" />
                        {item}
                      </li>
                    ))}
                  </ul>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* Roadmap */}
      <section id="roadmap" className="py-24 px-6 bg-white/[0.02] border-y border-white/5">
        <div className="max-w-4xl mx-auto">
          <div className="text-center mb-14">
            <h2 className="text-3xl font-bold">Roadmap</h2>
            <p className="mt-3 text-white/40">
              From verification SDK to full transaction intelligence platform.
            </p>
          </div>

          <div className="grid sm:grid-cols-3 gap-6">
            {roadmap.map((phase) => {
              const [, , text, dot] = colorMap[phase.color].split(" ");
              return (
                <div key={phase.phase}>
                  <div className={`text-xs font-bold uppercase tracking-widest mb-4 ${text}`}>
                    {phase.phase}
                  </div>
                  <ul className="space-y-3">
                    {phase.items.map((item) => (
                      <li key={item} className="flex items-start gap-2 text-sm text-white/60">
                        <span className={`mt-1.5 w-1.5 h-1.5 rounded-full flex-shrink-0 ${dot}`} />
                        {item}
                      </li>
                    ))}
                  </ul>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* CTA */}
      <section className="py-28 px-6 text-center relative overflow-hidden">
        <div className="absolute inset-0 -z-10 flex items-center justify-center">
          <div className="w-[500px] h-[300px] rounded-full bg-violet-700/15 blur-[100px]" />
        </div>
        <h2 className="text-4xl font-bold max-w-xl mx-auto leading-tight">
          The Stripe + Analytics layer for{" "}
          <span className="text-transparent bg-clip-text bg-gradient-to-r from-violet-400 to-cyan-400">
            Stellar payments
          </span>
        </h2>
        <p className="mt-5 text-white/40 max-w-md mx-auto">
          Stop writing custom polling loops. Start shipping payment-aware applications.
        </p>
        <div className="mt-10 flex flex-wrap items-center justify-center gap-4">
          <a
            href="https://github.com"
            className="flex items-center gap-2 px-7 py-3 rounded-lg bg-violet-600 hover:bg-violet-500 text-white font-medium transition-colors"
          >
            <ExternalLink size={16} />
            View on GitHub
          </a>
          <a
            href="#features"
            className="px-7 py-3 rounded-lg border border-white/10 hover:border-white/20 text-white/60 hover:text-white font-medium transition-colors"
          >
            Read the docs
          </a>
        </div>
      </section>

      {/* Footer */}
      <footer className="border-t border-white/5 py-8 px-6">
        <div className="max-w-6xl mx-auto flex flex-col sm:flex-row items-center justify-between gap-4 text-sm text-white/25">
          <span className="font-mono font-bold text-white/40">
            TX<span className="text-violet-400/60">Sure</span>
          </span>
          <span>Intelligent payment infrastructure for the Stellar ecosystem.</span>
        </div>
      </footer>
    </main>
  );
}
