# UI diff: hand-written vs twinui

hand-written: `/home/jqwop/github/twinui/target/ui-diff/before-twinui-tablet`  
twinui: `/home/jqwop/github/twinui/target/ui-diff/now-twinui-tablet`

| mode / state | pixels changed | worst bounds Δ (dp) | accepted IDs | TalkBack differs |
|---|---|---|---|---|
| dark / contacts-list@empty | 0.3% | 1.0 | 1 | yes |
| dark / contacts-list@extreme | 3.5% | 0.5 | 22 | yes |
| dark / contacts-list@special | 1.1% | 1.0 | 19 | yes |
| dark / contacts-list@typical | 0.6% | 1.0 | 10 | yes |
| dark / home@empty | 0.4% | 1.0 | 0 | yes |
| dark / home@extreme | 7.1% | 1.0 | 0 | yes |
| dark / home@special | 0.8% | 1.0 | 0 | yes |
| dark / home@typical | 1.0% | 1.0 | 0 | yes |
| dark / settings@empty | 2.0% | 1.0 | 1 | yes |
| dark / settings@extreme | 2.0% | 1.0 | 1 | yes |
| dark / settings@special | 2.0% | 1.0 | 1 | yes |
| dark / settings@typical | 2.0% | 1.0 | 1 | yes |
| large-text / contacts-list@empty | 3.7% | 19.0 | 1 | yes |
| large-text / contacts-list@extreme | 16.3% | 5.5 | 19 | yes |
| large-text / contacts-list@special | 9.9% | 5.5 | 19 | yes |
| large-text / contacts-list@typical | 10.3% | 37.5 | 10 | yes |
| large-text / home@empty | 6.2% | 22.5 | 0 | yes |
| large-text / home@extreme | 15.3% | 17.5 | 0 | yes |
| large-text / home@special | 8.0% | 32.5 | 0 | yes |
| large-text / home@typical | 8.9% | 37.5 | 0 | yes |
| large-text / settings@empty | 12.1% | 33.5 | 1 | yes |
| large-text / settings@extreme | 12.1% | 33.5 | 1 | yes |
| large-text / settings@special | 12.1% | 33.5 | 1 | yes |
| large-text / settings@typical | 12.1% | 33.5 | 1 | yes |
| light / contacts-list@empty | 0.3% | 1.0 | 1 | yes |
| light / contacts-list@extreme | 3.6% | 0.5 | 22 | yes |
| light / contacts-list@special | 1.2% | 1.0 | 19 | yes |
| light / contacts-list@typical | 0.7% | 1.0 | 10 | yes |
| light / home@empty | 0.6% | 1.0 | 0 | yes |
| light / home@extreme | 6.8% | 1.0 | 0 | yes |
| light / home@special | 1.0% | 1.0 | 0 | yes |
| light / home@typical | 1.1% | 1.0 | 0 | yes |
| light / settings@empty | 3.5% | 1.0 | 1 | yes |
| light / settings@extreme | 3.5% | 1.0 | 1 | yes |
| light / settings@special | 3.5% | 1.0 | 1 | yes |
| light / settings@typical | 3.5% | 1.0 | 1 | yes |

## dark / contacts-list@empty

![dark contacts-list@empty](dark-contacts-list@empty.webp)

Pixels changed: **0.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-import | [644.0, 344.0, 1232.0, 402.0] | [644.0, 344.0, 1232.0, 402.0] | 0.0 |  |
| contacts-empty-add | [48.0, 344.0, 636.0, 400.0] | [48.0, 345.0, 636.0, 401.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## dark / contacts-list@extreme

![dark contacts-list@extreme](dark-contacts-list@extreme.webp)

Pixels changed: **3.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 165.0, 1139.0, 193.0] | [33.0, 165.0, 600.5, 193.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-call | [1151.0, 168.0, 1195.0, 212.0] | [1149.0, 166.0, 1197.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-edit | [1203.0, 168.0, 1247.0, 212.0] | [1201.0, 166.0, 1249.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 269.0, 1139.0, 297.0] | [33.0, 269.0, 600.5, 297.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [1151.0, 272.0, 1195.0, 316.0] | [1149.0, 270.0, 1197.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [1203.0, 272.0, 1247.0, 316.0] | [1201.0, 270.0, 1249.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 373.0, 1139.0, 401.0] | [33.0, 373.0, 600.5, 401.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [1151.0, 376.0, 1195.0, 420.0] | [1149.0, 374.0, 1197.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [1203.0, 376.0, 1247.0, 420.0] | [1201.0, 374.0, 1249.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 477.0, 1139.0, 505.0] | [33.0, 477.0, 600.5, 505.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [1151.0, 480.0, 1195.0, 524.0] | [1149.0, 478.0, 1197.0, 526.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [1203.0, 480.0, 1247.0, 524.0] | [1201.0, 478.0, 1249.0, 526.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 581.0, 1139.0, 609.0] | [33.0, 581.0, 600.5, 609.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [1151.0, 584.0, 1195.0, 628.0] | [1149.0, 582.0, 1197.0, 630.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [1203.0, 584.0, 1247.0, 628.0] | [1201.0, 582.0, 1249.0, 630.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.0, 685.0, 1139.0, 713.0] | [33.0, 685.0, 600.5, 713.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [1151.0, 688.0, 1195.0, 732.0] | [1149.0, 686.0, 1197.0, 734.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [1203.0, 688.0, 1247.0, 732.0] | [1201.0, 686.0, 1249.0, 734.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-name | [33.0, 789.0, 1139.0, 800.0] | [33.0, 789.0, 600.5, 800.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-6-call | [1151.0, 792.0, 1195.0, 800.0] | [1149.0, 790.0, 1197.0, 800.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-edit | [1203.0, 792.0, 1247.0, 800.0] | [1201.0, 790.0, 1249.0, 800.0] | 2.0 | touch target: 48 dp around the 44 dp circle |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## dark / contacts-list@special

![dark contacts-list@special](dark-contacts-list@special.webp)

Pixels changed: **1.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 165.0, 1139.0, 193.0] | [33.0, 165.0, 109.5, 193.0] | 1029.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-call | [1151.0, 168.5, 1195.0, 212.5] | [1149.0, 166.5, 1197.0, 214.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-edit | [1203.0, 168.5, 1247.0, 212.5] | [1201.0, 166.5, 1249.0, 214.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 269.5, 1139.0, 300.5] | [33.0, 269.5, 127.5, 300.5] | 1011.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [1151.0, 276.0, 1195.0, 320.0] | [1149.0, 274.0, 1197.0, 322.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [1203.0, 276.0, 1247.0, 320.0] | [1201.0, 274.0, 1249.0, 322.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 380.5, 1139.0, 408.5] | [33.0, 380.5, 148.0, 408.5] | 991.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [1151.0, 383.5, 1195.0, 427.5] | [1149.0, 381.5, 1197.0, 429.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [1203.0, 383.5, 1247.0, 427.5] | [1201.0, 381.5, 1249.0, 429.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 484.5, 1139.0, 512.5] | [33.0, 484.5, 302.5, 512.5] | 836.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [1151.0, 487.5, 1195.0, 531.5] | [1149.0, 485.5, 1197.0, 533.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [1203.0, 487.5, 1247.0, 531.5] | [1201.0, 485.5, 1249.0, 533.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 588.5, 1139.0, 616.5] | [33.0, 588.5, 159.0, 616.5] | 980.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [1151.0, 591.5, 1195.0, 635.5] | [1149.0, 589.5, 1197.0, 637.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [1203.0, 591.5, 1247.0, 635.5] | [1201.0, 589.5, 1249.0, 637.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.0, 692.5, 1139.0, 720.5] | [33.0, 692.5, 274.0, 720.5] | 865.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [1151.0, 695.5, 1195.0, 739.5] | [1149.0, 693.5, 1197.0, 741.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [1203.0, 695.5, 1247.0, 739.5] | [1201.0, 693.5, 1249.0, 741.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 787.5, 636.0, 800.0] | [16.0, 788.5, 636.0, 800.0] | 1.0 |  |
| contacts-import | [644.0, 787.5, 1264.0, 800.0] | [644.0, 787.5, 1264.0, 800.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## dark / contacts-list@typical

![dark contacts-list@typical](dark-contacts-list@typical.webp)

Pixels changed: **0.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 165.0, 1139.0, 193.0] | [33.0, 165.0, 124.5, 193.0] | 1014.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [1203.0, 168.0, 1247.0, 212.0] | [1201.0, 166.0, 1249.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [1151.0, 168.0, 1195.0, 212.0] | [1149.0, 166.0, 1197.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 269.0, 1139.0, 297.0] | [33.0, 269.0, 112.5, 297.0] | 1026.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [1203.0, 272.0, 1247.0, 316.0] | [1201.0, 270.0, 1249.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [1151.0, 272.0, 1195.0, 316.0] | [1149.0, 270.0, 1197.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 373.0, 1139.0, 401.0] | [33.0, 373.0, 100.5, 401.0] | 1038.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [1203.0, 376.0, 1247.0, 420.0] | [1201.0, 374.0, 1249.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [1151.0, 376.0, 1195.0, 420.0] | [1149.0, 374.0, 1197.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 468.0, 636.0, 524.0] | [16.0, 469.0, 636.0, 525.0] | 1.0 |  |
| contacts-import | [644.0, 468.0, 1264.0, 526.0] | [644.0, 468.0, 1264.0, 526.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## dark / home@empty

![dark home@empty](dark-home@empty.webp)

Pixels changed: **0.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 424.0] | [16.0, 364.0, 1264.0, 424.0] | 0.0 |  |
| home-settings | [17.0, 441.0, 1263.0, 497.0] | [16.0, 440.0, 1264.0, 496.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: 'None added'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'
- only twinui: 'None saved yet'

## dark / home@extreme

![dark home@extreme](dark-home@extreme.webp)

Pixels changed: **7.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 749.0] | [16.0, 364.0, 1264.0, 749.0] | 0.0 |  |
| home-settings | [17.0, 766.0, 1263.0, 800.0] | [16.0, 765.0, 1264.0, 800.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## dark / home@special

![dark home@special](dark-home@special.webp)

Pixels changed: **0.8%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 680.0] | [16.0, 364.0, 1264.0, 680.0] | 0.0 |  |
| home-settings | [17.0, 697.0, 1263.0, 753.0] | [16.0, 696.0, 1264.0, 752.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## dark / home@typical

![dark home@typical](dark-home@typical.webp)

Pixels changed: **1.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 653.0] | [16.0, 364.0, 1264.0, 653.0] | 0.0 |  |
| home-settings | [17.0, 670.0, 1263.0, 726.0] | [16.0, 669.0, 1264.0, 725.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## dark / settings@empty

![dark settings@empty](dark-settings@empty.webp)

Pixels changed: **2.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'dark'
- only twinui: 'Back'
- only twinui: 'light'

## dark / settings@extreme

![dark settings@extreme](dark-settings@extreme.webp)

Pixels changed: **2.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'dark'
- only twinui: 'Back'
- only twinui: 'light'

## dark / settings@special

![dark settings@special](dark-settings@special.webp)

Pixels changed: **2.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'dark'
- only twinui: 'Back'
- only twinui: 'light'

## dark / settings@typical

![dark settings@typical](dark-settings@typical.webp)

Pixels changed: **2.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'dark'
- only twinui: 'Back'
- only twinui: 'light'

## large-text / contacts-list@empty

![large-text contacts-list@empty](large-text-contacts-list@empty.webp)

Pixels changed: **3.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [591.5, 36.0, 688.5, 64.0] | [592.5, 36.0, 687.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-import | [644.0, 347.5, 1232.0, 408.0] | [644.0, 361.5, 1232.0, 426.0] | 18.0 |  |
| contacts-empty-add | [48.0, 347.5, 636.0, 406.0] | [48.0, 362.5, 636.0, 425.0] | 19.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## large-text / contacts-list@extreme

![large-text contacts-list@extreme](large-text-contacts-list@extreme.webp)

Pixels changed: **16.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [591.5, 36.0, 688.5, 64.0] | [592.5, 36.0, 687.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 171.5, 1139.0, 200.5] | [33.0, 183.0, 712.0, 217.0] | 427.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-call | [1151.0, 177.0, 1195.0, 221.0] | [1149.0, 190.0, 1197.0, 238.0] | 17.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-edit | [1203.0, 177.0, 1247.0, 221.0] | [1201.0, 190.0, 1249.0, 238.0] | 17.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 280.5, 1139.0, 309.5] | [33.0, 299.0, 712.0, 333.0] | 427.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [1151.0, 286.0, 1195.0, 330.0] | [1149.0, 306.0, 1197.0, 354.0] | 24.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [1203.0, 286.0, 1247.0, 330.0] | [1201.0, 306.0, 1249.0, 354.0] | 24.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 389.5, 1139.0, 418.5] | [33.0, 415.0, 712.0, 449.0] | 427.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [1151.0, 395.0, 1195.0, 439.0] | [1149.0, 422.0, 1197.0, 470.0] | 31.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [1203.0, 395.0, 1247.0, 439.0] | [1201.0, 422.0, 1249.0, 470.0] | 31.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 498.5, 1139.0, 527.5] | [33.0, 531.0, 712.0, 565.0] | 427.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [1151.0, 504.0, 1195.0, 548.0] | [1149.0, 538.0, 1197.0, 586.0] | 38.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [1203.0, 504.0, 1247.0, 548.0] | [1201.0, 538.0, 1249.0, 586.0] | 38.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 607.5, 1139.0, 636.5] | [33.0, 647.0, 712.0, 681.0] | 427.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [1151.0, 613.0, 1195.0, 657.0] | [1149.0, 654.0, 1197.0, 702.0] | 45.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [1203.0, 613.0, 1247.0, 657.0] | [1201.0, 654.0, 1249.0, 702.0] | 45.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.0, 716.5, 1139.0, 745.5] | [33.0, 763.0, 712.0, 797.0] | 427.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [1151.0, 722.0, 1195.0, 766.0] | [1149.0, 770.0, 1197.0, 800.0] | 48.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [1203.0, 722.0, 1247.0, 766.0] | [1201.0, 770.0, 1249.0, 800.0] | 48.0 | touch target: 48 dp around the 44 dp circle |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: 'Other • Extended family member Extended family member Extended family member '
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## large-text / contacts-list@special

![large-text contacts-list@special](large-text-contacts-list@special.webp)

Pixels changed: **9.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [591.5, 36.0, 688.5, 64.0] | [592.5, 36.0, 687.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 171.5, 1139.0, 203.5] | [33.0, 183.0, 124.5, 217.0] | 1014.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-call | [1151.0, 180.5, 1195.0, 224.5] | [1149.0, 190.5, 1197.0, 238.5] | 14.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-edit | [1203.0, 180.5, 1247.0, 224.5] | [1201.0, 190.5, 1249.0, 238.5] | 14.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 287.5, 1139.0, 325.5] | [33.0, 299.5, 145.5, 336.5] | 993.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [1151.0, 301.5, 1195.0, 345.5] | [1149.0, 310.5, 1197.0, 358.5] | 13.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [1203.0, 301.5, 1247.0, 345.5] | [1201.0, 310.5, 1249.0, 358.5] | 13.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 413.5, 1139.0, 442.5] | [33.0, 423.5, 171.0, 457.5] | 968.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [1151.0, 419.0, 1195.0, 463.0] | [1149.0, 430.5, 1197.0, 478.5] | 15.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [1203.0, 419.0, 1247.0, 463.0] | [1201.0, 430.5, 1249.0, 478.5] | 15.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 522.5, 1139.0, 551.5] | [33.0, 539.5, 354.0, 573.5] | 785.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [1151.0, 528.0, 1195.0, 572.0] | [1149.0, 546.5, 1197.0, 594.5] | 22.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [1203.0, 528.0, 1247.0, 572.0] | [1201.0, 546.5, 1249.0, 594.5] | 22.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 631.5, 1139.0, 660.5] | [33.0, 655.5, 183.0, 689.5] | 956.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [1151.0, 637.0, 1195.0, 681.0] | [1149.0, 662.5, 1197.0, 710.5] | 29.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [1203.0, 637.0, 1247.0, 681.0] | [1201.0, 662.5, 1249.0, 710.5] | 29.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.0, 740.5, 1139.0, 769.5] | [33.0, 771.5, 322.5, 800.0] | 816.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [1151.0, 746.0, 1195.0, 790.0] | [1149.0, 778.5, 1197.0, 800.0] | 32.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [1203.0, 746.0, 1247.0, 790.0] | [1201.0, 778.5, 1249.0, 800.0] | 32.5 | touch target: 48 dp around the 44 dp circle |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: 'Other'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## large-text / contacts-list@typical

![large-text contacts-list@typical](large-text-contacts-list@typical.webp)

Pixels changed: **10.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [591.5, 36.0, 688.5, 64.0] | [592.5, 36.0, 687.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 171.5, 1139.0, 200.5] | [33.0, 183.0, 142.5, 217.0] | 996.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [1203.0, 177.0, 1247.0, 221.0] | [1201.0, 190.0, 1249.0, 238.0] | 17.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [1151.0, 177.0, 1195.0, 221.0] | [1149.0, 190.0, 1197.0, 238.0] | 17.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 280.5, 1139.0, 309.5] | [33.0, 299.0, 128.5, 333.0] | 1010.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [1203.0, 286.0, 1247.0, 330.0] | [1201.0, 306.0, 1249.0, 354.0] | 24.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [1151.0, 286.0, 1195.0, 330.0] | [1149.0, 306.0, 1197.0, 354.0] | 24.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 389.5, 1139.0, 418.5] | [33.0, 415.0, 114.0, 449.0] | 1025.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [1203.0, 395.0, 1247.0, 439.0] | [1201.0, 422.0, 1249.0, 470.0] | 31.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [1151.0, 395.0, 1195.0, 439.0] | [1149.0, 422.0, 1197.0, 470.0] | 31.0 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 489.5, 636.0, 548.0] | [16.0, 523.0, 636.0, 585.5] | 37.5 |  |
| contacts-import | [644.0, 489.5, 1264.0, 550.0] | [644.0, 522.0, 1264.0, 586.5] | 36.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## large-text / home@empty

![large-text home@empty](large-text-home@empty.webp)

Pixels changed: **6.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 47.0, 1264.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 206.5] | [16.0, 129.5, 1264.0, 218.0] | 11.5 |  |
| home-places | [646.0, 222.5, 1264.0, 361.0] | [646.0, 234.0, 1264.0, 378.5] | 17.5 |  |
| home-contacts | [16.0, 222.5, 634.0, 361.0] | [16.0, 234.0, 634.0, 378.5] | 17.5 |  |
| home-readout | [16.0, 377.0, 1264.0, 441.0] | [16.0, 394.5, 1264.0, 460.5] | 19.5 |  |
| home-settings | [17.0, 458.0, 1263.0, 516.5] | [16.0, 476.5, 1264.0, 539.0] | 22.5 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: 'None added'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'
- only twinui: 'None saved yet'

## large-text / home@extreme

![large-text home@extreme](large-text-home@extreme.webp)

Pixels changed: **15.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 47.0, 1264.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 206.5] | [16.0, 129.5, 1264.0, 218.0] | 11.5 |  |
| home-places | [646.0, 222.5, 1264.0, 361.0] | [646.0, 234.0, 1264.0, 378.5] | 17.5 |  |
| home-contacts | [16.0, 222.5, 634.0, 361.0] | [16.0, 234.0, 634.0, 378.5] | 17.5 |  |
| home-readout | [16.0, 377.0, 1264.0, 800.0] | [16.0, 394.5, 1264.0, 800.0] | 17.5 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## large-text / home@special

![large-text home@special](large-text-home@special.webp)

Pixels changed: **8.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 47.0, 1264.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 206.5] | [16.0, 129.5, 1264.0, 218.0] | 11.5 |  |
| home-places | [646.0, 222.5, 1264.0, 361.0] | [646.0, 234.0, 1264.0, 378.5] | 17.5 |  |
| home-contacts | [16.0, 222.5, 634.0, 361.0] | [16.0, 234.0, 634.0, 378.5] | 17.5 |  |
| home-readout | [16.0, 377.0, 1264.0, 737.5] | [16.0, 394.5, 1264.0, 770.0] | 32.5 |  |
| home-settings | [17.0, 754.5, 1263.0, 800.0] | [16.0, 786.0, 1264.0, 800.0] | 31.5 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: 'Settings'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## large-text / home@typical

![large-text home@typical](large-text-home@typical.webp)

Pixels changed: **8.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 47.0, 1264.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 206.5] | [16.0, 129.5, 1264.0, 218.0] | 11.5 |  |
| home-places | [646.0, 222.5, 1264.0, 361.0] | [646.0, 234.0, 1264.0, 378.5] | 17.5 |  |
| home-contacts | [16.0, 222.5, 634.0, 361.0] | [16.0, 234.0, 634.0, 378.5] | 17.5 |  |
| home-readout | [16.0, 377.0, 1264.0, 698.0] | [16.0, 394.5, 1264.0, 735.5] | 37.5 |  |
| home-settings | [17.0, 715.0, 1263.0, 773.5] | [16.0, 751.5, 1264.0, 800.0] | 36.5 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## large-text / settings@empty

![large-text settings@empty](large-text-settings@empty.webp)

Pixels changed: **12.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [595.5, 36.0, 685.0, 64.0] | [596.5, 36.0, 684.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 200.0, 1239.0, 293.0] | [847.5, 208.5, 1239.0, 308.5] | 15.5 |  |
| settings-theme-light | [444.0, 200.0, 835.5, 293.0] | [444.0, 208.5, 835.5, 308.5] | 15.5 |  |
| settings-theme-system | [41.0, 200.0, 432.0, 293.0] | [41.0, 208.5, 432.0, 308.5] | 15.5 |  |
| settings-delete-account | [41.0, 438.0, 1239.0, 492.5] | [41.0, 456.5, 1239.0, 515.0] | 22.5 |  |
| settings-version | [41.0, 654.5, 1239.0, 722.0] | [41.0, 682.0, 1239.0, 755.5] | 33.5 |  |
| settings-version-value | [41.0, 686.5, 129.0, 713.0] | [41.0, 716.0, 126.0, 746.5] | 33.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## large-text / settings@extreme

![large-text settings@extreme](large-text-settings@extreme.webp)

Pixels changed: **12.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [595.5, 36.0, 685.0, 64.0] | [596.5, 36.0, 684.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 200.0, 1239.0, 293.0] | [847.5, 208.5, 1239.0, 308.5] | 15.5 |  |
| settings-theme-light | [444.0, 200.0, 835.5, 293.0] | [444.0, 208.5, 835.5, 308.5] | 15.5 |  |
| settings-theme-system | [41.0, 200.0, 432.0, 293.0] | [41.0, 208.5, 432.0, 308.5] | 15.5 |  |
| settings-delete-account | [41.0, 438.0, 1239.0, 492.5] | [41.0, 456.5, 1239.0, 515.0] | 22.5 |  |
| settings-version | [41.0, 654.5, 1239.0, 722.0] | [41.0, 682.0, 1239.0, 755.5] | 33.5 |  |
| settings-version-value | [41.0, 686.5, 129.0, 713.0] | [41.0, 716.0, 126.0, 746.5] | 33.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## large-text / settings@special

![large-text settings@special](large-text-settings@special.webp)

Pixels changed: **12.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [595.5, 36.0, 685.0, 64.0] | [596.5, 36.0, 684.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 200.0, 1239.0, 293.0] | [847.5, 208.5, 1239.0, 308.5] | 15.5 |  |
| settings-theme-light | [444.0, 200.0, 835.5, 293.0] | [444.0, 208.5, 835.5, 308.5] | 15.5 |  |
| settings-theme-system | [41.0, 200.0, 432.0, 293.0] | [41.0, 208.5, 432.0, 308.5] | 15.5 |  |
| settings-delete-account | [41.0, 438.0, 1239.0, 492.5] | [41.0, 456.5, 1239.0, 515.0] | 22.5 |  |
| settings-version | [41.0, 654.5, 1239.0, 722.0] | [41.0, 682.0, 1239.0, 755.5] | 33.5 |  |
| settings-version-value | [41.0, 686.5, 129.0, 713.0] | [41.0, 716.0, 126.0, 746.5] | 33.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## large-text / settings@typical

![large-text settings@typical](large-text-settings@typical.webp)

Pixels changed: **12.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [595.5, 36.0, 685.0, 64.0] | [596.5, 36.0, 684.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 200.0, 1239.0, 293.0] | [847.5, 208.5, 1239.0, 308.5] | 15.5 |  |
| settings-theme-light | [444.0, 200.0, 835.5, 293.0] | [444.0, 208.5, 835.5, 308.5] | 15.5 |  |
| settings-theme-system | [41.0, 200.0, 432.0, 293.0] | [41.0, 208.5, 432.0, 308.5] | 15.5 |  |
| settings-delete-account | [41.0, 438.0, 1239.0, 492.5] | [41.0, 456.5, 1239.0, 515.0] | 22.5 |  |
| settings-version | [41.0, 654.5, 1239.0, 722.0] | [41.0, 682.0, 1239.0, 755.5] | 33.5 |  |
| settings-version-value | [41.0, 686.5, 129.0, 713.0] | [41.0, 716.0, 126.0, 746.5] | 33.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## light / contacts-list@empty

![light contacts-list@empty](light-contacts-list@empty.webp)

Pixels changed: **0.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-import | [644.0, 344.0, 1232.0, 402.0] | [644.0, 344.0, 1232.0, 402.0] | 0.0 |  |
| contacts-empty-add | [48.0, 344.0, 636.0, 400.0] | [48.0, 345.0, 636.0, 401.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## light / contacts-list@extreme

![light contacts-list@extreme](light-contacts-list@extreme.webp)

Pixels changed: **3.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 165.0, 1139.0, 193.0] | [33.0, 165.0, 600.5, 193.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-call | [1151.0, 168.0, 1195.0, 212.0] | [1149.0, 166.0, 1197.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-edit | [1203.0, 168.0, 1247.0, 212.0] | [1201.0, 166.0, 1249.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 269.0, 1139.0, 297.0] | [33.0, 269.0, 600.5, 297.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [1151.0, 272.0, 1195.0, 316.0] | [1149.0, 270.0, 1197.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [1203.0, 272.0, 1247.0, 316.0] | [1201.0, 270.0, 1249.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 373.0, 1139.0, 401.0] | [33.0, 373.0, 600.5, 401.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [1151.0, 376.0, 1195.0, 420.0] | [1149.0, 374.0, 1197.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [1203.0, 376.0, 1247.0, 420.0] | [1201.0, 374.0, 1249.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 477.0, 1139.0, 505.0] | [33.0, 477.0, 600.5, 505.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [1151.0, 480.0, 1195.0, 524.0] | [1149.0, 478.0, 1197.0, 526.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [1203.0, 480.0, 1247.0, 524.0] | [1201.0, 478.0, 1249.0, 526.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 581.0, 1139.0, 609.0] | [33.0, 581.0, 600.5, 609.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [1151.0, 584.0, 1195.0, 628.0] | [1149.0, 582.0, 1197.0, 630.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [1203.0, 584.0, 1247.0, 628.0] | [1201.0, 582.0, 1249.0, 630.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.0, 685.0, 1139.0, 713.0] | [33.0, 685.0, 600.5, 713.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [1151.0, 688.0, 1195.0, 732.0] | [1149.0, 686.0, 1197.0, 734.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [1203.0, 688.0, 1247.0, 732.0] | [1201.0, 686.0, 1249.0, 734.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-name | [33.0, 789.0, 1139.0, 800.0] | [33.0, 789.0, 600.5, 800.0] | 538.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-6-call | [1151.0, 792.0, 1195.0, 800.0] | [1149.0, 790.0, 1197.0, 800.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-edit | [1203.0, 792.0, 1247.0, 800.0] | [1201.0, 790.0, 1249.0, 800.0] | 2.0 | touch target: 48 dp around the 44 dp circle |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## light / contacts-list@special

![light contacts-list@special](light-contacts-list@special.webp)

Pixels changed: **1.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 165.0, 1139.0, 193.0] | [33.0, 165.0, 109.5, 193.0] | 1029.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-call | [1151.0, 168.5, 1195.0, 212.5] | [1149.0, 166.5, 1197.0, 214.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-edit | [1203.0, 168.5, 1247.0, 212.5] | [1201.0, 166.5, 1249.0, 214.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 269.5, 1139.0, 300.5] | [33.0, 269.5, 127.5, 300.5] | 1011.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [1151.0, 276.0, 1195.0, 320.0] | [1149.0, 274.0, 1197.0, 322.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [1203.0, 276.0, 1247.0, 320.0] | [1201.0, 274.0, 1249.0, 322.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 380.5, 1139.0, 408.5] | [33.0, 380.5, 148.0, 408.5] | 991.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [1151.0, 383.5, 1195.0, 427.5] | [1149.0, 381.5, 1197.0, 429.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [1203.0, 383.5, 1247.0, 427.5] | [1201.0, 381.5, 1249.0, 429.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 484.5, 1139.0, 512.5] | [33.0, 484.5, 302.5, 512.5] | 836.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [1151.0, 487.5, 1195.0, 531.5] | [1149.0, 485.5, 1197.0, 533.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [1203.0, 487.5, 1247.0, 531.5] | [1201.0, 485.5, 1249.0, 533.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 588.5, 1139.0, 616.5] | [33.0, 588.5, 159.0, 616.5] | 980.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [1151.0, 591.5, 1195.0, 635.5] | [1149.0, 589.5, 1197.0, 637.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [1203.0, 591.5, 1247.0, 635.5] | [1201.0, 589.5, 1249.0, 637.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.0, 692.5, 1139.0, 720.5] | [33.0, 692.5, 274.0, 720.5] | 865.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [1151.0, 695.5, 1195.0, 739.5] | [1149.0, 693.5, 1197.0, 741.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [1203.0, 695.5, 1247.0, 739.5] | [1201.0, 693.5, 1249.0, 741.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 787.5, 636.0, 800.0] | [16.0, 788.5, 636.0, 800.0] | 1.0 |  |
| contacts-import | [644.0, 787.5, 1264.0, 800.0] | [644.0, 787.5, 1264.0, 800.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## light / contacts-list@typical

![light contacts-list@typical](light-contacts-list@typical.webp)

Pixels changed: **0.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [600.0, 36.0, 680.5, 64.0] | [600.0, 36.0, 680.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 165.0, 1139.0, 193.0] | [33.0, 165.0, 124.5, 193.0] | 1014.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [1203.0, 168.0, 1247.0, 212.0] | [1201.0, 166.0, 1249.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [1151.0, 168.0, 1195.0, 212.0] | [1149.0, 166.0, 1197.0, 214.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 269.0, 1139.0, 297.0] | [33.0, 269.0, 112.5, 297.0] | 1026.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [1203.0, 272.0, 1247.0, 316.0] | [1201.0, 270.0, 1249.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [1151.0, 272.0, 1195.0, 316.0] | [1149.0, 270.0, 1197.0, 318.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 373.0, 1139.0, 401.0] | [33.0, 373.0, 100.5, 401.0] | 1038.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [1203.0, 376.0, 1247.0, 420.0] | [1201.0, 374.0, 1249.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [1151.0, 376.0, 1195.0, 420.0] | [1149.0, 374.0, 1197.0, 422.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 468.0, 636.0, 524.0] | [16.0, 469.0, 636.0, 525.0] | 1.0 |  |
| contacts-import | [644.0, 468.0, 1264.0, 526.0] | [644.0, 468.0, 1264.0, 526.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'
- only twinui: 'Call'
- only twinui: 'Edit'

## light / home@empty

![light home@empty](light-home@empty.webp)

Pixels changed: **0.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 424.0] | [16.0, 364.0, 1264.0, 424.0] | 0.0 |  |
| home-settings | [17.0, 441.0, 1263.0, 497.0] | [16.0, 440.0, 1264.0, 496.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: 'None added'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'
- only twinui: 'None saved yet'

## light / home@extreme

![light home@extreme](light-home@extreme.webp)

Pixels changed: **6.8%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 749.0] | [16.0, 364.0, 1264.0, 749.0] | 0.0 |  |
| home-settings | [17.0, 766.0, 1263.0, 800.0] | [16.0, 765.0, 1264.0, 800.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## light / home@special

![light home@special](light-home@special.webp)

Pixels changed: **1.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 680.0] | [16.0, 364.0, 1264.0, 680.0] | 0.0 |  |
| home-settings | [17.0, 697.0, 1263.0, 753.0] | [16.0, 696.0, 1264.0, 752.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## light / home@typical

![light home@typical](light-home@typical.webp)

Pixels changed: **1.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [1208.0, 44.0, 1264.0, 100.0] | [1208.0, 44.0, 1264.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 1264.0, 200.0] | [16.0, 124.0, 1264.0, 200.0] | 0.0 |  |
| home-places | [646.0, 216.0, 1264.0, 348.0] | [646.0, 216.0, 1264.0, 348.0] | 0.0 |  |
| home-contacts | [16.0, 216.0, 634.0, 348.0] | [16.0, 216.0, 634.0, 348.0] | 0.0 |  |
| home-readout | [16.0, 364.0, 1264.0, 653.0] | [16.0, 364.0, 1264.0, 653.0] | 0.0 |  |
| home-settings | [17.0, 670.0, 1263.0, 726.0] | [16.0, 669.0, 1264.0, 725.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '\ue8b8'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## light / settings@empty

![light settings@empty](light-settings@empty.webp)

Pixels changed: **3.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@extreme

![light settings@extreme](light-settings@extreme.webp)

Pixels changed: **3.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@special

![light settings@special](light-settings@special.webp)

Pixels changed: **3.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@typical

![light settings@typical](light-settings@typical.webp)

Pixels changed: **3.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [603.0, 36.0, 677.5, 64.0] | [603.0, 36.0, 677.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [847.5, 192.0, 1239.0, 280.0] | [847.5, 192.0, 1239.0, 281.0] | 1.0 |  |
| settings-theme-light | [444.0, 192.0, 835.5, 280.0] | [444.0, 192.0, 835.5, 281.0] | 1.0 |  |
| settings-theme-system | [41.0, 192.0, 432.0, 280.0] | [41.0, 192.0, 432.0, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 417.0, 1239.0, 469.0] | [41.0, 418.0, 1239.0, 470.0] | 1.0 |  |
| settings-version | [41.0, 619.0, 1239.0, 680.0] | [41.0, 620.0, 1239.0, 681.0] | 1.0 |  |
| settings-version-value | [41.0, 647.0, 109.5, 671.0] | [41.0, 648.0, 109.0, 672.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

