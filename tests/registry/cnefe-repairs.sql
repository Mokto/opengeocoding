COPY (
  WITH raw AS NOT MATERIALIZED (
    SELECT COD_UF AS uf_code, trim(CEP) AS cep, trim(NUM_ENDERECO) AS base,
           trim(concat_ws(' ', nullif(trim(NOM_TIPO_SEGLOGR), ''),
                               nullif(trim(NOM_TITULO_SEGLOGR), ''), trim(NOM_SEGLOGR))) AS street,
           coalesce(trim(DSC_MODIFICADOR), '') AS suffix, NV_GEO_COORD AS level,
           CAST(LONGITUDE AS FLOAT) AS x, CAST(LATITUDE AS FLOAT) AS y,
           LONGITUDE AS lon, LATITUDE AS lat
    FROM read_csv(getvariable('cnefe_csv'), delim := ';', quote := '', header := true, all_varchar := true)
    WHERE regexp_full_match(trim(NUM_ENDERECO), '[1-9][0-9]{0,4}')
      AND regexp_full_match(trim(CEP), '[0-9]{8}') AND trim(CEP) <> '00000000'
      AND nullif(trim(NOM_SEGLOGR), '') IS NOT NULL
      AND NOT regexp_matches(trim(NOM_SEGLOGR), '^SEM (DENOMINACA|NOME)')
  ), candidates AS (
    SELECT uf_code, street, cep, base, x, y, min(lon) AS lon, min(lat) AS lat
    FROM raw
    WHERE suffix <> '' AND level IN ('1', '2')
      AND x BETWEEN -74 AND -28 AND y BETWEEN -34 AND 6
      AND NOT regexp_matches(street, '[\t\r\n]')
    GROUP BY uf_code, street, cep, base, x, y
  ), modifiers AS (
    SELECT r.uf_code, r.street, r.cep, r.base, r.x, r.y,
           bool_or(r.suffix = '') AS plain, count(DISTINCT r.suffix) AS kinds, min(r.suffix) AS suffix
    FROM raw r SEMI JOIN candidates c USING (uf_code, street, cep, base, x, y)
    GROUP BY ALL
  )
  SELECT CASE c.uf_code
    WHEN '11' THEN 'ro' WHEN '12' THEN 'ac' WHEN '13' THEN 'am' WHEN '14' THEN 'rr'
    WHEN '15' THEN 'pa' WHEN '16' THEN 'ap' WHEN '17' THEN 'to' WHEN '21' THEN 'ma'
    WHEN '22' THEN 'pi' WHEN '23' THEN 'ce' WHEN '24' THEN 'rn' WHEN '25' THEN 'pb'
    WHEN '26' THEN 'pe' WHEN '27' THEN 'al' WHEN '28' THEN 'se' WHEN '29' THEN 'ba'
    WHEN '31' THEN 'mg' WHEN '32' THEN 'es' WHEN '33' THEN 'rj' WHEN '35' THEN 'sp'
    WHEN '41' THEN 'pr' WHEN '42' THEN 'sc' WHEN '43' THEN 'rs' WHEN '50' THEN 'ms'
    WHEN '51' THEN 'mt' WHEN '52' THEN 'go' WHEN '53' THEN 'df'
    ELSE error('unknown CNEFE state code: ' || c.uf_code) END AS uf,
    c.street, c.cep, c.base, c.lon, c.lat,
    -- empty: keep the bare number, ranked after any unmodified one
    CASE WHEN m.kinds = 1 AND m.suffix IN ('A', 'B', 'C') THEN m.suffix ELSE '' END AS suffix
  FROM candidates c JOIN modifiers m USING (uf_code, street, cep, base, x, y)
  WHERE NOT m.plain
  ORDER BY uf, street, cep, base, lon, lat
) TO (getvariable('cnefe_repairs')) (FORMAT CSV, DELIMITER '\t', HEADER, QUOTE '');
