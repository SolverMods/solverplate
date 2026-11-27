# -*- coding: utf-8 -*-
"""Lista wyróżników powiatów -> assets/wyrozniki.txt (KOD;nazwa;województwo).
Źródła: Wikiźródła "Polskie tablice rejestracyjne", Wikipedia "Tablice rejestracyjne w Polsce"
(wyróżniki dodatkowe), załącznik nr 13 do rozporządzenia Dz.U. 2024 poz. 1709."""
import os, re, sys

S = """
#dolnośląskie
DJ=Jelenia Góra|DL=Legnica|DB=Wałbrzych|DW/DX/VW=Wrocław|DBL=p. bolesławiecki|DDZ=p. dzierżoniowski|DGL=p. głogowski|DGR=p. górowski|DJA=p. jaworski|DJE=p. karkonoski|DKA=p. kamiennogórski|DKL=p. kłodzki|DLE=p. legnicki|DLB=p. lubański|DLU=p. lubiński|DLW=p. lwówecki|DMI=p. milicki|DOL=p. oleśnicki|DOA=p. oławski|DPL=p. polkowicki|DST=p. strzeliński|DSR=p. średzki|DSW=p. świdnicki|DTR=p. trzebnicki|DBA=p. wałbrzyski|DWL=p. wołowski|DWR/VWR/DWW/VWW=p. wrocławski|DZA=p. ząbkowicki|DZG=p. zgorzelecki|DZL=p. złotoryjski
#kujawsko-pomorskie
CB=Bydgoszcz|CG=Grudziądz|CT=Toruń|CW=Włocławek|CAL=p. aleksandrowski|CBR=p. brodnicki|CBY/CBC=p. bydgoski|CCH=p. chełmiński|CGD=p. golubsko-dobrzyński|CGR=p. grudziądzki|CIN=p. inowrocławski|CLI=p. lipnowski|CMG=p. mogileński|CNA=p. nakielski|CRA=p. radziejowski|CRY=p. rypiński|CSE=p. sępoleński|CSW=p. świecki|CTR=p. toruński|CTU=p. tucholski|CWA=p. wąbrzeski|CWL=p. włocławski|CZN=p. żniński
#lubelskie
LB=Biała Podlaska|LC=Chełm|LU=Lublin|LZ=Zamość|LBI=p. bialski|LBL=p. biłgorajski|LCH=p. chełmski|LHR=p. hrubieszowski|LJA=p. janowski|LKS=p. krasnostawski|LKR=p. kraśnicki|LLB=p. lubartowski|LUB/LVB=p. lubelski|LLE=p. łęczyński|LLU=p. łukowski|LOP=p. opolski|LPA=p. parczewski|LPU=p. puławski|LRA=p. radzyński|LRY=p. rycki|LSW=p. świdnicki|LTM=p. tomaszowski|LWL=p. włodawski|LZA=p. zamojski
#lubuskie
FG=Gorzów Wielkopolski|FZ=Zielona Góra|FGW=p. gorzowski|FKR=p. krośnieński|FMI=p. międzyrzecki|FNW=p. nowosolski|FSL=p. słubicki|FSD=p. strzelecko-drezdenecki|FSU=p. sulęciński|FSW=p. świebodziński|FWS=p. wschowski|FZI=p. zielonogórski|FZG=p. żagański|FZA=p. żarski
#łódzkie
EL/ED=Łódź|EP=Piotrków Trybunalski|ES=Skierniewice|EBE=p. bełchatowski|EBR=p. brzeziński|EKU=p. kutnowski|ELA=p. łaski|ELE=p. łęczycki|ELC=p. łowicki|ELW=p. łódzki wschodni|EOP=p. opoczyński|EPA=p. pabianicki|EPJ=p. pajęczański|EPI=p. piotrkowski|EPD=p. poddębicki|ERA=p. radomszczański|ERW=p. rawski|ESI=p. sieradzki|ESK=p. skierniewicki|ETM=p. tomaszowski|EWI=p. wieluński|EWE=p. wieruszowski|EZD=p. zduńskowolski|EZG=p. zgierski
#małopolskie
KR/KK=Kraków|KN=Nowy Sącz|KT=Tarnów|KBC/KBA=p. bocheński|KBR=p. brzeski|KCH=p. chrzanowski|KDA=p. dąbrowski|KGR=p. gorlicki|KRA/KRK=p. krakowski|KLI=p. limanowski|KMI=p. miechowski|KMY=p. myślenicki|KNS=p. nowosądecki|KNT=p. nowotarski|KOL=p. olkuski|KOS=p. oświęcimski|KPR=p. proszowicki|KSU=p. suski|KTA/JTA=p. tarnowski|KTT=p. tatrzański|KWA/JWA=p. wadowicki|KWI=p. wielicki
#mazowieckie
WB=Warszawa Bemowo|WA=Warszawa Białołęka|WD=Warszawa Bielany|WE=Warszawa Mokotów|WU=Warszawa Ochota|WF=Warszawa Praga-Południe|WH=Warszawa Praga-Północ|WI=Warszawa Śródmieście|WJ=Warszawa Targówek|WK=Warszawa Ursus|WN=Warszawa Ursynów|WT=Warszawa Wawer|WW=Warszawa Rembertów, Wilanów, Włochy|WY=Warszawa Wola|WX=Warszawa Żoliborz|WO=Ostrołęka|WP=Płock|WR=Radom|WS=Siedlce|WBR=p. białobrzeski|WCI=p. ciechanowski|WG=p. garwoliński|WGS=p. gostyniński|WGM/AGM=p. grodziski|WGR/AGR=p. grójecki|WKZ=p. kozienicki|WL=p. legionowski|WLI=p. lipski|WLS=p. łosicki|WM=p. miński|WMA=p. makowski|WML=p. mławski|WND=p. nowodworski|WOS=p. ostrołęcki|WOR=p. ostrowski|WOT=p. otwocki|WPI/WPA/WPW/WPX=p. piaseczyński|WPL/APL=p. płocki|WPN=p. płoński|WPR/WPP/WPS/APR=p. pruszkowski|WPZ=p. przasnyski|WPY=p. przysuski|WPU=p. pułtuski|WRA=p. radomski|WSI=p. siedlecki|WSE=p. sierpecki|WSC=p. sochaczewski|WSK=p. sokołowski|WSZ=p. szydłowiecki|WWE=p. węgrowski|WWL/WV=p. wołomiński|WWY=p. wyszkowski|WZ=p. warszawski zachodni|WZW=p. zwoleński|WZU=p. żuromiński|WZY=p. żyrardowski
#opolskie
OP=Opole|OB=p. brzeski|OGL=p. głubczycki|OK=p. kędzierzyńsko-kozielski|OKL=p. kluczborski|OKR=p. krapkowicki|ONA=p. namysłowski|ONY/ONX=p. nyski|OOL=p. oleski|OPO=p. opolski|OPR=p. prudnicki|OST=p. strzelecki
#podkarpackie
RK=Krosno|RP=Przemyśl|RZ=Rzeszów|RT=Tarnobrzeg|RBI=p. bieszczadzki|RBR=p. brzozowski|RDE=p. dębicki|RJA=p. jarosławski|RJS/YJS=p. jasielski|RKL=p. kolbuszowski|RKR/YKR=p. krośnieński|RLS=p. leski|RLE=p. leżajski|RLU=p. lubaczowski|RLA=p. łańcucki|RMI=p. mielecki|RNI=p. niżański|RPR=p. przemyski|RPZ=p. przeworski|RRS=p. ropczycko-sędziszowski|RZE/RZZ/RZR=p. rzeszowski|RSA=p. sanocki|RST=p. stalowowolski|RSR=p. strzyżowski|RTA=p. tarnobrzeski
#podlaskie
BI=Białystok|BL=Łomża|BS=Suwałki|BAU=p. augustowski|BIA/BIB=p. białostocki|BBI=p. bielski|BGR=p. grajewski|BHA=p. hajnowski|BKL=p. kolneński|BLM=p. łomżyński|BMN=p. moniecki|BSE=p. sejneński|BSI=p. siemiatycki|BSK=p. sokólski|BSU=p. suwalski|BWM=p. wysokomazowiecki|BZA=p. zambrowski
#pomorskie
GD=Gdańsk|GA=Gdynia|GS=Słupsk|GSP=Sopot|GBY=p. bytowski|GCH=p. chojnicki|GCZ=p. człuchowski|GDA/XDA=p. gdański|GKA/GKY/GKZ=p. kartuski|GKS=p. kościerski|GKW=p. kwidzyński|GLE=p. lęborski|GMB=p. malborski|GND=p. nowodworski|GPU=p. pucki|GSL=p. słupski|GST/XST=p. starogardzki|GSZ=p. sztumski|GTC=p. tczewski|GWE/GWO=p. wejherowski
#śląskie
SB=Bielsko-Biała|SY=Bytom|SH=Chorzów|SC=Częstochowa|SD=Dąbrowa Górnicza|SG=Gliwice|SJZ=Jastrzębie-Zdrój|SJ=Jaworzno|SK=Katowice|SM=Mysłowice|SPI=Piekary Śląskie|SL/SRS=Ruda Śląska|SR=Rybnik|SI=Siemianowice Śląskie|SO=Sosnowiec|SW=Świętochłowice|ST=Tychy|SZ=Zabrze|SZO=Żory|SBE/SBN/SE=p. będziński|SBI/IBI=p. bielski|SBL=p. bieruńsko-lędziński|SCI/SCN/ICI=p. cieszyński|SCZ=p. częstochowski|SGL/IGL=p. gliwicki|SKL=p. kłobucki|SLU=p. lubliniecki|SMI=p. mikołowski|SMY=p. myszkowski|SPS/IPS=p. pszczyński|SRC/IRC=p. raciborski|SRB=p. rybnicki|STA/ITA=p. tarnogórski|SWD/SWZ=p. wodzisławski|SZA=p. zawierciański|SZY=p. żywiecki
#świętokrzyskie
TK=Kielce|TBU=p. buski|TJE=p. jędrzejowski|TKA=p. kazimierski|TKI/TKC/TKM/TKP=p. kielecki|TKN=p. konecki|TOP=p. opatowski|TOS=p. ostrowiecki|TPI=p. pińczowski|TSA=p. sandomierski|TSK=p. skarżyski|TST=p. starachowicki|TSZ=p. staszowski|TLW=p. włoszczowski
#warmińsko-mazurskie
NE=Elbląg|NO=Olsztyn|NBA=p. bartoszycki|NBR=p. braniewski|NDZ=p. działdowski|NEB=p. elbląski|NEL=p. ełcki|NGI=p. giżycki|NGO=p. gołdapski|NIL=p. iławski|NKE=p. kętrzyński|NLI=p. lidzbarski|NMR=p. mrągowski|NNI=p. nidzicki|NNM=p. nowomiejski|NOE=p. olecki|NOL=p. olsztyński|NOS/NOT/NOX=p. ostródzki|NPI=p. piski|NSZ=p. szczycieński|NWE=p. węgorzewski
#wielkopolskie
PK/PA=Kalisz|PN/PKO=Konin|PL=Leszno|PO/PY/PX/MO=Poznań|PCH=p. chodzieski|PCT=p. czarnkowsko-trzcianecki|PGN=p. gnieźnieński|PGS=p. gostyński|PGO=p. grodziski|PJA=p. jarociński|PKA=p. kaliski|PKE=p. kępiński|PKL=p. kolski|PKN=p. koniński|PKS=p. kościański|PKR=p. krotoszyński|PLE=p. leszczyński|PMI=p. międzychodzki|PNT=p. nowotomyski|POB=p. obornicki|POS=p. ostrowski|POT=p. ostrzeszowski|PP=p. pilski|PPL=p. pleszewski|PZ/POZ=p. poznański|PRA=p. rawicki|PSL=p. słupecki|PSZ=p. szamotulski|PSE=p. śremski|PSR=p. średzki|PTU/MTU=p. turecki|PWA=p. wągrowiecki|PWL=p. wolsztyński|PWR=p. wrzesiński|PZL=p. złotowski
#zachodniopomorskie
ZK=Koszalin|ZS/ZZ=Szczecin|ZSW=Świnoujście|ZBI=p. białogardzki|ZCH=p. choszczeński|ZDR=p. drawski|ZGL=p. goleniowski|ZGY=p. gryficki|ZGR=p. gryfiński|ZKA=p. kamieński|ZKL=p. kołobrzeski|ZKO=p. koszaliński|ZLO=p. łobeski|ZMY=p. myśliborski|ZPL=p. policki|ZPY=p. pyrzycki|ZSL=p. sławieński|ZST=p. stargardzki|ZSZ=p. szczecinecki|ZSD=p. świdwiński|ZWA=p. wałecki
"""

woj, out, seen = "", [], set()
for linia in S.strip().splitlines():
    linia = linia.strip()
    if linia.startswith("#"):
        woj = linia[1:]
        continue
    for tok in linia.split("|"):
        kody, nazwa = tok.split("=")
        nazwa = nazwa.replace("p. ", "powiat ")
        for k in kody.split("/"):
            assert re.fullmatch(r"[A-Z]{2,3}", k), k
            assert k not in seen, k
            seen.add(k)
            out.append((k, nazwa, woj))
out.sort()
cel = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "wyrozniki.txt")
with open(cel, "w", encoding="utf-8", newline="\n") as f:
    for k, n, w in out:
        f.write(f"{k};{n};{w}\n")
print(len(out), "kodow zapisanych")
