import { Closing, Footer } from "../components/Closing.tsx";
import { Hero } from "../components/Hero.tsx";
import { HowItWorks } from "../components/HowItWorks.tsx";
import { Nav } from "../components/Nav.tsx";
import { Principles } from "../components/Principles.tsx";
import { Proof } from "../components/Proof.tsx";

export default function Home() {
  return (
    <>
      <Nav />
      <main>
        <Hero />
        <HowItWorks />
        <Proof />
        <Principles />
        <Closing />
      </main>
      <Footer />
    </>
  );
}
