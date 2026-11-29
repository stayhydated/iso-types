# Catalog and data coverage

Choose an example page based on the data your application needs. The catalog
browser covers all 22 maintained catalogs. Enter a code or supported alias to
see its canonical spelling, or filter the list by code or display name.

| Page | Catalogs and APIs |
| --- | --- |
| Countries & subdivisions | ISO 3166-1 and 3166-2 with subdivision kinds and hierarchy. |
| Address fields & labels | Country address schemas, fields, labels, templates, and postal examples. |
| Currencies | ISO 4217 with country tender, formatting precision, and cash rounding. |
| Languages & scripts | ISO 639-1, 639-5, and 15924 with language groups, scripts, and population estimates. |
| Measurement units | Units, ICU4X conversions, and ranked CLDR usage preferences. |
| Regional preferences | Week, clock, calendar, measurement, paper, and numbering defaults. |
| Geographic regions | UN M49 hierarchy, region countries, and country ancestry. |
| Time zones | IANA zones, country associations, Jiff transitions, and ICU4X names. |
| Telephone data | Calling codes, shared/global code relationships, and phone parsing/validation. |
| Accounts, locations & markets | IBAN validation, UN/LOCODE listings, and MIC CSV lookup. |
| All catalogs & subsets | Catalog values including ISO 639-2, 639-3, 5218, and months. Typed subsets. |

The subset examples select Canada and US markets, US subdivisions, and length
units. Use the same macro in your application.
[Declare an application subset](catalog-values.md#declare-the-subset-your-application-accepts)

Data follows the repository's pinned current/common scope. Unit preferences are
ranked metadata, including mixed components and formatting rules. The conversion
example delegates numerical conversion to ICU4X and reports incompatible units.
Regional defaults can be overridden by application users. CLDR language
population figures include second-language use.
