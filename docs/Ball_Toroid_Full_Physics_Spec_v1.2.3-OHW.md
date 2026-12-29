# Ball-Toroid 100 kW – Komplett fysik-, metod- och verifieringsspecifikation
**Rev. v1.2.3-OHW** | CERN-OHL-S v2 / MIT / CC-BY-SA 4.0

**Omfattning:** R = 198,0 mm, 8 × Ø60,0 mm Si₃N₄ vid 45,0° delning, 4500 rpm kulvarvtal, utväxling 21/13 ≈ 1,6154 → ≈ 2785,7 rpm axel, ≈ 342,8 Nm vid 100,0 kW, vakuummantel 0,50–0,55 bar, AMB-gap 0,40–0,60 mm, hard trip < 0,30 mm.

---

## (a) Formelsamling med enheter [SI]

### A1. Hertzisk kontakt (sfär–toroidränna)
Kontaktellipticitetsparametrar \(\mathcal{E}(e),\ \mathcal{K}(e)\) enligt standard Hertz-tabeller.  
Maximalt kontakttryck:
\[
p_0 = \frac{3F}{2\pi a b}\quad [\text{Pa}]
\]
Sub-surface skjuvspänning \(\tau_{\max}\) och djup \(z_0\) enligt klassisk Hertz för elliptisk kontakt.  
Konformitet: \(k_c = R_{\text{spår}}/r_{\text{kula}}\). **Låst startvärde: 1.04** (FEM-bekräftelse pågår).

### A2. Magnetiskt tryck och virvelströmmar
\[
p_{\text{mag}} = \frac{B^2}{2\mu_0}\quad [\text{Pa}]
\]
Skindjup:
\[
\delta = \sqrt{\frac{2}{\omega\mu\sigma}}\quad [\text{m}]
\]
Joule-förlust från \(\mathbf{J} = \sigma(\mathbf{E} + \mathbf{v}\times\mathbf{B})\).

### A3. AMB-styvhet (linjär modell)
\[
F_x = k_x x + k_i i_x
\]
Stabilitetsvillkor: öppen-loop-styvhet > 0 och tillräcklig fas-/förstärkningsmarginal.

### A4. Windage (överslag)
\[
P_{\text{windage}} \propto C_d\,\rho\,v^3\,A
\]
Reynolds- och Taylor-tal avgör regim. Knudsen-tal \(\text{Kn} = \lambda/L\) vid 0,50–0,55 bar ligger i kontinuum/övergångsregim, inte högvakuum.

### A5. Växel (ISO 6336-stil)
Kontaktspänning \(\sigma_H\) och rotböjning \(\sigma_F\) enligt standardformler för \(z_1=13\), \(z_2=21\). Profilförskjutning krävs för att undvika underskärning på 13T.

### A6. Effektbalans
\[
P_{\text{in,total}} = P_{\text{shaft}} + P_{\text{aux}} + \sum P_{\text{loss},i}
\]
\[
\eta_{\text{sys}} = \frac{P_{\text{shaft}}}{P_{\text{in,total}}}
\]

### A7. Signalbehandling
3-punkts median + EMA \(\alpha=0{,}2\).  
Hard-trip på rågap oberoende av filter.  
\(\chi_{1766}\): normaliserad vibrations-/strain-metrik över 3-cykelsfönster. Alarm vid ≥ 1.0.

### A8. 8 Hz-synkning och m = hf / c²
Referenspuls: 8,00 Hz (exakt 125 ms-cykel). Sekundär: 7,83 Hz.

\[
m = \frac{h f}{c^2}
\]

- f = 8,00 Hz → m₈ = 5,898 × 10⁻⁵⁰ kg
- f = 7,83 Hz → m = 5,773 × 10⁻⁵⁰ kg
- ω₈ = 50,2655 rad/s

Fasreferens:
\[
\phi_8(t) = 50{,}2655 \, t
\]

Används som låst bärvåg och tidsvågsreferens. Inte en klassisk vilomassa.

### A9. Densitet-flödesmodell (Stage 6)
Vortex-tangentialhastighet skalas med densitet:
\[
v_\theta \propto \frac{1}{\sqrt{\rho}}
\]
Högre densitet dämpar medelflöde och minskar spridning. Spiralackumulation förblir stabil. Används endast som Stage 6-observation – påverkar inte låsta parametrar.

---

## (b) Härledningar & numeriska tabeller

| Parameter | Värde | Status |
|-----------|-------|--------|
| Tangentialhastighet @ 4500 rpm | 93,3 m/s | Beräknad |
| Centrifugalacceleration | ≈ 44 km/s² | Beräknad |
| Axelvarvtal (21/13) | 2785,7 rpm | Beräknad |
| Nominellt moment @ 100 kW | 342,8 Nm | Beräknad |
| Intern kedja | 104 → 102,5 → 100 kW | Modell |
| Total η-mål | 86–87 % | [B2] tills P_in,total mäts |
| AMB-gap | 0,40–0,60 mm | Spec |
| Hard trip | < 0,30 mm | Spec |
| Vakuum | 0,50–0,55 bar | Spec |
| m (8 Hz) | 5,898 × 10⁻⁵⁰ kg | Låst |
| ω₈ | 50,2655 rad/s | Låst |
| k_c start | 1.04 | Låst (FEM pending) |

**Hertz-känslighet (kvalitativ):**  
\(p_0\) sjunker när \(k_c\) närmar sig 1 och när AMB avlastar radiell last. Exakta tabeller kräver materialdata (E, ν) och lastfall.

**Notering:** Alla Hertz-, windage- och AMB-siffror ovan är modellberoende tills FEM/bänkdata finns. Markeras [B2] tills verifierade.

---

## (c) Protokoll & algoritmer

### C1. Hysteres (v1.2.3)
```
if rising and rpm >= 3000: pump_on = true
if falling and rpm < 2800: pump_on = false
```
Dwell/anti-chatter rekommenderas.

### C2. Hard-trip
```
if gap_raw_mm < 0.30: fault_mask |= GAP_LOW; emergency_stop()
```
Oberoende av EMA.

### C3. verify_bench_csv.py
- Hystereskontroll  
- Bitmask-avkodning  
- Trapetsintegration av energi  
- CHI_1766-misskontroll  
- Fallback om kolumner saknas  

### C4. 3→6→9→12
- 3 Observe: rå CSV  
- 6 Measure: Ψ, Ω, S = Ψ·Ω  
- 9 Test: H₀ vs H₁  
- 12 Feedback: uppdatera gränser eller parkera i B_n  

---

## (d) Risk- & parkeringslogg B_n

| ID | Punkt | Status | Åtgärd |
|----|-------|--------|--------|
| B1 | Totalverkningsgrad 86–87 % | [B2] | Kräver uppmätt P_in,total |
| B2 | Hertz p₀ och L₁₀ | [B2] | FEM + materialdata |
| B3 | AMB-styvhet och marginaler | [B2] | Linjär/olinjär modell + mätning |
| B4 | χ₁₇₆₆-definition | Verified | Låst i kod |
| B5 | 13T-underskärning | [B1] | Profilförskjutning krävs |
| B6 | Windage vid 0,50–0,55 bar | [B2] | Reynolds/Taylor-beräkning |

---

## (e) Checklista för nästa grindsteg

1. **CAD/FEM**  
   - Lås spårkonformitet \(k_c = 1.04\)  
   - Kör Hertz + strukturell FEM med < 5 % mesh-drift  
   - Verifiera 16 × M10 12.9 + H7/g6-förspänning  

2. **Kall bänk**  
   - Kör verify_bench_csv.py mot sim_log och första bänklogg  
   - Bekräfta hysteres, hard-trip och bitmask  
   - Mät gap_raw, tryck, ström, vibration  

3. **Dellast**  
   - Dokumentera P_in,total och axeleffekt  
   - Beräkna verklig η_sys med osäkerhetsbudget  
   - Uppdatera B_n-logg  

---

**Sammanfattning**  
Specifikationen är uppdaterad med densitet-flödesmodellen (Stage 6) och förbättrad låsning av k_c och χ₁₇₆₆. 8 Hz-synkningen och m = hf/c² förblir låsta. Nästa kritiska steg är CAD/FEM-låsning av Hertz-konformitet.
