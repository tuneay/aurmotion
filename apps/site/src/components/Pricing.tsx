"use client";

import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useState } from "react";
import {
  type Billing,
  bestYearlySaving,
  dollars,
  type Plan,
  type Price,
  plans,
  priceOf,
  yearlySavingOf,
} from "../content/pricing.ts";
import { promo } from "../content/promo.ts";
import { signupFor } from "../content/site.ts";
import { t } from "../motion/tokens.ts";
import { Button } from "./Button.tsx";
import { OkMark } from "./Marks.tsx";
import styles from "./Pricing.module.css";
import { usePromoLive } from "./PromoBar.tsx";
import section from "./Section.module.css";

const BILLINGS = [
  { id: "monthly", label: "Monthly" },
  { id: "yearly", label: "Yearly" },
] as const satisfies readonly { id: Billing; label: string }[];

/**
 * Three plans, yearly first. The middle one is the recommendation: raised, with the only primary
 * action. While an offer runs, yearly prices show what they were before it.
 */
export function Pricing() {
  const [billing, setBilling] = useState<Billing>("yearly");
  const promoLive = usePromoLive();
  const off = promoLive ? promo.yearlyOff : null;
  return (
    <section id="pricing" className={section.section}>
      <div className={section.inner}>
        <header className={`${section.header} ${styles.header}`}>
          <h2 className={section.title}>Pay for films, not seats.</h2>
          <p className={section.lead}>
            Every plan has the whole director. Credits pay for what renders; edits, previews,
            comments and sharing are free.
          </p>
          <BillingSwitch value={billing} onChange={setBilling} saving={bestYearlySaving(off)} />
        </header>
        <ul className={styles.plans}>
          {plans.map((plan) => (
            <PlanCard
              key={plan.id}
              plan={plan}
              billing={billing}
              price={priceOf(plan, billing, off)}
              saving={yearlySavingOf(plan, off)}
              firstYear={off !== null}
              onYearly={() => setBilling("yearly")}
            />
          ))}
        </ul>
        <p className={styles.note}>
          Prices in US dollars, before tax. If a render fails on our side, its credits come back.
        </p>
      </div>
    </section>
  );
}

interface BillingSwitchProps {
  value: Billing;
  onChange: (billing: Billing) => void;
  /** The best yearly saving, in percent, named on the yearly option. */
  saving: number;
}

/** Two options on one track; the selection slides to the chosen one (motion.move). */
function BillingSwitch({ value, onChange, saving }: BillingSwitchProps) {
  const reduce = useReducedMotion() ?? false;
  return (
    <fieldset className={styles.switch}>
      <legend className={styles.legend}>Billing</legend>
      {BILLINGS.map((b) => (
        <button
          key={b.id}
          type="button"
          className={styles.option}
          aria-pressed={value === b.id}
          onClick={() => onChange(b.id)}
        >
          {value === b.id && (
            <motion.span
              layoutId="billing"
              className={styles.thumb}
              transition={reduce ? { duration: 0 } : t.move}
            />
          )}
          <span className={styles.optionLabel}>{b.label}</span>
          {b.id === "yearly" && <span className={styles.saving}>Save {saving}%</span>}
        </button>
      ))}
    </fieldset>
  );
}

interface PlanCardProps {
  plan: Plan;
  billing: Billing;
  price: Price;
  /** Dollars yearly billing saves against monthly over the first year. */
  saving: number;
  /** The saving holds for the first year only, while the offer runs. */
  firstYear: boolean;
  onYearly: () => void;
}

function PlanCard({ plan, billing, price, saving, firstYear, onYearly }: PlanCardProps) {
  const credits = plan.credits.amount.toLocaleString("en-US");
  return (
    <li className={`${styles.plan} ${plan.recommended ? styles.recommended : ""}`}>
      <div className={styles.top}>
        <h3 className={styles.name}>{plan.name}</h3>
        {plan.recommended && <span className={styles.badge}>Recommended</span>}
      </div>
      <p className={styles.pitch}>{plan.pitch}</p>
      <div className={styles.price}>
        {price.before !== null && <s className={styles.before}>{dollars(price.before)}</s>}
        <Amount value={price.perMonth} />
        <span className={styles.per}>/ month</span>
      </div>
      <p className={styles.billed}>{billedLine(plan, billing, price)}</p>
      <div className={styles.action}>
        <Button
          href={signupFor(plan.id, billing)}
          kind={plan.recommended ? "primary" : "secondary"}
          size="m"
        >
          {plan.action}
        </Button>
      </div>
      {/* What paying yearly is worth, in dollars; on monthly it is one press away. */}
      <p className={styles.worth}>
        {saving === 0 ? null : billing === "yearly" ? (
          `You save ${dollars(saving)} ${firstYear ? "in the first year" : "a year"}`
        ) : (
          <button type="button" className={styles.nudge} onClick={onYearly}>
            Save {dollars(saving)} with yearly billing
          </button>
        )}
      </p>
      <p className={styles.credits}>
        {plan.credits.per === "once" ? `${credits} credits to start` : `${credits} credits a month`}
      </p>
      <ul className={styles.features}>
        {plan.includes && <li className={styles.includes}>Everything in {plan.includes}, plus</li>}
        {plan.features.map((f) => (
          <li key={f} className={styles.feature}>
            <OkMark className={styles.check} />
            {f}
          </li>
        ))}
      </ul>
    </li>
  );
}

/** What one charge comes to, said plainly; an offer names both years. */
function billedLine(plan: Plan, billing: Billing, price: Price): string {
  if (plan.monthly === 0) return "Free to start";
  if (billing === "monthly") return "Billed monthly";
  if (price.before === null) return `Billed ${dollars(price.charge)} yearly`;
  return `${dollars(price.charge)} for the first year, then ${dollars(price.before * 12)} yearly`;
}

/**
 * The price, which moves because it changed: the old figure leaves upward (motion.exit) and the
 * new one rises into place (motion.quick). Under reduced motion they only cross-fade.
 */
function Amount({ value }: { value: number }) {
  const reduce = useReducedMotion() ?? false;
  return (
    <span className={styles.amount}>
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.span
          key={value}
          className={styles.figure}
          initial={reduce ? { opacity: 0 } : { opacity: 0, y: "0.4em" }}
          animate={{ opacity: 1, y: 0 }}
          exit={
            reduce
              ? { opacity: 0, transition: t.exit }
              : { opacity: 0, y: "-0.4em", transition: t.exit }
          }
          transition={t.quick}
        >
          {dollars(value)}
        </motion.span>
      </AnimatePresence>
    </span>
  );
}
