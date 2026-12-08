#!/bin/sh
set -eu
sql=$(cd "$(dirname "$0")" && pwd)/cnefe-repairs.sql
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
cat > input.csv <<'CSV'
COD_UF;CEP;NUM_ENDERECO;NOM_TIPO_SEGLOGR;NOM_TITULO_SEGLOGR;NOM_SEGLOGR;DSC_MODIFICADOR;NV_GEO_COORD;LONGITUDE;LATITUDE
32;29026013;55;RUA;;DAS FLORES;A;1;-40.35;-20.3
32;29026013;55;RUA;;DAS FLORES;A;1;-40.35;-20.3
32;29026013;55;RUA;;DAS FLORES;;1;-40.36;-20.3
32;29026013;56;RUA;;DAS FLORES;B;1;-40.35;-20.3
32;29026013;56;RUA;;DAS FLORES;;3;-40.3500001;-20.3
32;29026013;57;RUA;;DAS FLORES;C;1;-40.35;-20.3
32;29026013;57;RUA;;DAS FLORES;A;2;-40.35;-20.3
32;29026013;58;RUA;;DAS FLORES;B;3;-40.35;-20.3
32;29026013;59;RUA;;DAS FLORES;KM;1;-40.35;-20.3
CSV
duckdb -bail -cmd "SET VARIABLE cnefe_csv = 'input.csv'; SET VARIABLE cnefe_repairs = 'repairs.tsv';" -f "$sql"
printf 'uf\tstreet\tcep\tbase\tlon\tlat\tsuffix\nes\tRUA DAS FLORES\t29026013\t55\t-40.35\t-20.3\tA\n' > expected.tsv
diff -u expected.tsv repairs.tsv
