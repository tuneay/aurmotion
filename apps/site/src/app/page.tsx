import { Closing, Footer } from "../components/Closing.tsx";
import { Faq } from "../components/Faq.tsx";
import { Films } from "../components/Films.tsx";
import { Hero } from "../components/Hero.tsx";
import { HowItWorks } from "../components/HowItWorks.tsx";
import { Nav } from "../components/Nav.tsx";
import { Pricing } from "../components/Pricing.tsx";
import { Principles } from "../components/Principles.tsx";
import { Proof } from "../components/Proof.tsx";

/**
 * The page sells the subscription in the order a buyer decides: what it makes (hero and reel,
 * films), how it works, why to trust it (proof, principles), what it costs, what is left to ask.
 */
export default function Home() {
  return (
    <>
      <Nav />
      <main>
        <Hero />
        <Films />
        <HowItWorks />
        <Proof />
        <Principles />
        <Pricing />
        <Faq />
        <Closing />
      </main>
      <Footer />
    </>
  );
}
