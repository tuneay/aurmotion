// Account (urun-akisi.md §2, §12): credits with their reserve, the usage ledger per film and
// step, the team with roles, billing.
import { Avatar, Badge, Button, EmptyState, Meter, Notice, Table } from "../../src/index";
import { ACCOUNT, AVAILABLE, BALANCE, credits, PEOPLE, USED } from "./film";
import { type Fill, Page, Section } from "./shell";

export function AccountScreen({ fill }: { readonly fill: Fill }) {
  const used = fill === "empty" ? 0 : USED;
  const balance = fill === "empty" ? ACCOUNT.plan.monthly : BALANCE;
  const reserved = fill === "empty" ? 0 : ACCOUNT.reserved;
  const available = fill === "empty" ? ACCOUNT.plan.monthly : AVAILABLE;
  return (
    <Page
      title="Hesap"
      actions={<Badge>{fill === "empty" ? "örnek: ilk ay" : "örnek veri"}</Badge>}
    >
      {fill === "error" ? (
        <Notice state="error" action={<Button variant="ghost">Kartı güncelle</Button>}>
          Ödeme alınamadı. {ACCOUNT.plan.renews}'e kadar kart güncellenmezse plan duraklar; krediler
          ve projeler silinmez.
        </Notice>
      ) : null}
      <div className="s-two">
        <Section title="Krediler">
          <Meter
            label="Bu ay"
            value={used}
            maxValue={ACCOUNT.plan.monthly}
            valueText={`${credits.format(used)} / ${credits.format(ACCOUNT.plan.monthly)} kullanıldı`}
          />
          <Table
            label="Kredi durumu"
            columns={[
              { id: "k", label: "" },
              { id: "v", label: "Kredi", align: "end" },
            ]}
            rows={[
              { id: "balance", cells: ["Bakiye", credits.format(balance)] },
              { id: "reserved", cells: ["Rezerve (süren render)", credits.format(reserved)] },
            ]}
            footer={["Kullanılabilir", credits.format(available)]}
          />
          <p className="s-note">
            Kredi, film başına harcanan tek birimdir. Pahalı adımdan önce tahmin gösterilir;
            onaylanınca kredi rezerve edilir, iş bitince kesinleşir, kalanı geri döner. Sistem
            kaynaklı başarısızlıkta iade otomatiktir.
          </p>
        </Section>
        <Section title="Plan ve faturalama">
          <Table
            label="Plan"
            columns={[
              { id: "k", label: "" },
              { id: "v", label: "" },
            ]}
            rows={[
              {
                id: "plan",
                cells: [
                  "Plan",
                  `${ACCOUNT.plan.name} · ${credits.format(ACCOUNT.plan.monthly)} kredi / ay`,
                ],
              },
              { id: "renews", cells: ["Yenileme", ACCOUNT.plan.renews] },
              {
                id: "card",
                cells: [
                  "Ödeme",
                  fill === "error" ? (
                    <Badge key="s" state="error">
                      kart reddedildi
                    </Badge>
                  ) : (
                    <Badge key="s" state="ok">
                      kart kayıtlı
                    </Badge>
                  ),
                ],
              },
            ]}
          />
          <div className="s-row">
            <Button variant="ghost">Faturaları gör</Button>
            <Button variant="ghost">Planı değiştir</Button>
          </div>
        </Section>
      </div>
      <Section title="Kullanım geçmişi">
        {fill === "empty" ? (
          <EmptyState title="Henüz kullanım yok">
            İlk film kredi harcayınca her adım burada kalem kalem görünür.
          </EmptyState>
        ) : (
          <Table
            label="Kullanım geçmişi"
            columns={[
              { id: "film", label: "Film" },
              { id: "step", label: "Adım" },
              { id: "credits", label: "Kredi", align: "end" },
            ]}
            rows={ACCOUNT.usage.map((u) => ({
              id: u.id,
              cells: [u.film, u.step, credits.format(u.credits)],
            }))}
            footer={["Toplam", "", credits.format(USED)]}
          />
        )}
      </Section>
      <Section title="Ekip" actions={<Button>Davet et</Button>}>
        <Table
          label="Ekip"
          columns={[
            { id: "who", label: "Kişi" },
            { id: "role", label: "Rol" },
          ]}
          rows={(fill === "empty" ? [PEOPLE.tuna] : ACCOUNT.team).map((m) => ({
            id: m.name,
            cells: [
              <span key="who" className="s-person">
                <Avatar person={m} /> {m.name}
              </span>,
              <Badge key="role">{m.role}</Badge>,
            ],
          }))}
        />
      </Section>
    </Page>
  );
}
