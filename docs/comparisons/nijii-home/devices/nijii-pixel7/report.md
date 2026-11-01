# UI diff: hand-written vs twinui

hand-written: `/home/jqwop/github/twinui/target/ui-diff/before-nijii-pixel7`  
twinui: `/home/jqwop/github/twinui/target/ui-diff/now-nijii-pixel7`

| mode / state | pixels changed | worst bounds Δ (dp) | accepted IDs | TalkBack differs |
|---|---|---|---|---|
| dark / contacts-list@empty | 1.3% | 1.9 | 1 | yes |
| dark / contacts-list@extreme | 8.2% | 1.2 | 15 | yes |
| dark / contacts-list@special | 8.4% | 2.3 | 19 | yes |
| dark / contacts-list@typical | 3.1% | 1.5 | 10 | yes |
| dark / home@empty | 2.3% | 1.9 | 0 | yes |
| dark / home@extreme | 8.0% | 1.9 | 0 | yes |
| dark / home@special | 4.9% | 1.9 | 0 | yes |
| dark / home@typical | 5.6% | 1.9 | 0 | yes |
| dark / settings@empty | 4.1% | 5.3 | 1 | yes |
| dark / settings@extreme | 4.1% | 5.3 | 1 | yes |
| dark / settings@special | 4.1% | 3.8 | 1 | yes |
| dark / settings@typical | 4.1% | 4.6 | 1 | yes |
| large-text / contacts-list@empty | 5.4% | 22.5 | 1 | yes |
| large-text / contacts-list@extreme | 25.1% | inf | 19 | yes |
| large-text / contacts-list@special | 24.3% | inf | 19 | yes |
| large-text / contacts-list@typical | 16.0% | 40.4 | 10 | yes |
| large-text / home@empty | 10.6% | 26.7 | 0 | yes |
| large-text / home@extreme | 18.5% | inf | 0 | yes |
| large-text / home@special | 15.6% | inf | 0 | yes |
| large-text / home@typical | 16.6% | inf | 0 | yes |
| large-text / settings@empty | 16.3% | 47.6 | 1 | yes |
| large-text / settings@extreme | 16.3% | 47.6 | 1 | yes |
| large-text / settings@special | 16.3% | 47.6 | 1 | yes |
| large-text / settings@typical | 16.3% | 47.6 | 1 | yes |
| light / contacts-list@empty | 1.4% | 1.9 | 1 | yes |
| light / contacts-list@extreme | 9.0% | 1.2 | 15 | yes |
| light / contacts-list@special | 9.6% | 2.3 | 19 | yes |
| light / contacts-list@typical | 3.5% | 1.5 | 10 | yes |
| light / home@empty | 2.9% | 1.9 | 0 | yes |
| light / home@extreme | 8.6% | 1.9 | 0 | yes |
| light / home@special | 5.7% | 1.9 | 0 | yes |
| light / home@typical | 6.3% | 1.9 | 0 | yes |
| light / settings@empty | 5.4% | 5.3 | 1 | yes |
| light / settings@extreme | 5.4% | 5.3 | 1 | yes |
| light / settings@special | 5.4% | 3.8 | 1 | yes |
| light / settings@typical | 5.4% | 4.6 | 1 | yes |

## dark / contacts-list@empty

![dark contacts-list@empty](dark-contacts-list@empty.webp)

Pixels changed: **1.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-add | [48.0, 372.6, 201.5, 428.6] | [48.0, 374.5, 201.5, 430.5] | 1.9 |  |
| contacts-empty-import | [209.5, 372.6, 363.4, 430.9] | [209.5, 373.3, 363.4, 431.6] | 0.7 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## dark / contacts-list@extreme

![dark contacts-list@extreme](dark-contacts-list@extreme.webp)

Pixels changed: **8.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 193.1, 269.7, 221.3] | [33.1, 193.5, 269.7, 221.7] | 0.4 |  |
| contacts-item-0-edit | [334.1, 196.2, 378.3, 240.4] | [332.2, 195.0, 380.2, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 196.2, 326.1, 240.4] | [280.0, 195.0, 328.0, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 297.9, 269.7, 326.1] | [33.1, 298.3, 269.7, 326.5] | 0.4 |  |
| contacts-item-1-call | [281.9, 301.0, 326.1, 345.1] | [280.0, 299.8, 328.0, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 301.0, 378.3, 345.1] | [332.2, 299.8, 380.2, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 402.7, 269.7, 430.9] | [33.1, 403.0, 269.7, 431.2] | 0.3 |  |
| contacts-item-2-edit | [334.1, 405.7, 378.3, 449.9] | [332.2, 404.6, 380.2, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 405.7, 326.1, 449.9] | [280.0, 404.6, 328.0, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 507.4, 269.7, 535.6] | [33.1, 507.8, 269.7, 536.0] | 0.4 |  |
| contacts-item-3-edit | [334.1, 510.5, 378.3, 554.7] | [332.2, 509.3, 380.2, 557.3] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [281.9, 510.5, 326.1, 554.7] | [280.0, 509.3, 328.0, 557.3] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 612.2, 269.7, 640.4] | [33.1, 612.6, 269.7, 640.8] | 0.4 |  |
| contacts-item-4-call | [281.9, 615.2, 326.1, 659.4] | [280.0, 614.1, 328.0, 662.1] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [334.1, 615.2, 378.3, 659.4] | [332.2, 614.1, 380.2, 662.1] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 717.0, 269.7, 745.1] | [33.1, 717.3, 269.7, 745.5] | 0.4 |  |
| contacts-item-5-edit | [334.1, 720.0, 378.3, 764.2] | [332.2, 718.9, 380.2, 766.9] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-call | [281.9, 720.0, 326.1, 764.2] | [280.0, 718.9, 328.0, 766.9] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-name | [33.1, 821.7, 269.7, 849.9] | [33.1, 822.1, 269.7, 850.3] | 0.4 |  |
| contacts-item-6-edit | [334.1, 824.8, 378.3, 869.0] | [332.2, 823.6, 380.2, 871.6] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-call | [281.9, 824.8, 326.1, 869.0] | [280.0, 823.6, 328.0, 871.6] | 2.6 | touch target: 48 dp around the 44 dp circle |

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
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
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
- only twinui: 'Call'
- only twinui: 'Edit'

## dark / contacts-list@special

![dark contacts-list@special](dark-contacts-list@special.webp)

Pixels changed: **8.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 193.1, 269.7, 221.3] | [33.1, 193.5, 109.3, 221.7] | 160.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [334.1, 197.0, 378.3, 241.1] | [332.2, 195.0, 380.2, 243.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 197.0, 326.1, 241.1] | [280.0, 195.0, 328.0, 243.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 299.4, 269.7, 330.7] | [33.1, 298.7, 126.9, 329.1] | 142.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [281.9, 306.3, 326.1, 350.5] | [280.0, 303.2, 328.0, 351.2] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 306.3, 378.3, 350.5] | [332.2, 303.2, 380.2, 351.2] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 411.8, 269.7, 440.0] | [33.1, 409.5, 148.2, 437.7] | 121.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [334.1, 414.9, 378.3, 459.0] | [332.2, 411.0, 380.2, 459.0] | 3.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 414.9, 326.1, 459.0] | [280.0, 411.0, 328.0, 459.0] | 3.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 516.6, 269.7, 544.8] | [33.1, 514.3, 269.7, 542.5] | 2.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-edit | [334.1, 519.6, 378.3, 563.8] | [332.2, 515.8, 380.2, 563.8] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [281.9, 519.6, 326.1, 563.8] | [280.0, 515.8, 328.0, 563.8] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 621.3, 269.7, 649.5] | [33.1, 619.0, 158.9, 647.2] | 110.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [281.9, 624.4, 326.1, 668.6] | [280.0, 620.6, 328.0, 668.6] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [334.1, 624.4, 378.3, 668.6] | [332.2, 620.6, 380.2, 668.6] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 726.1, 269.7, 754.3] | [33.1, 723.8, 269.7, 752.0] | 2.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-edit | [334.1, 729.1, 378.3, 773.3] | [332.2, 725.3, 380.2, 773.3] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-call | [281.9, 729.1, 326.1, 773.3] | [280.0, 725.3, 328.0, 773.3] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 821.7, 201.5, 877.7] | [16.0, 820.6, 201.5, 876.6] | 1.1 |  |
| contacts-import | [209.5, 821.7, 395.4, 880.0] | [209.5, 819.4, 395.4, 877.7] | 2.3 |  |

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
- only hand-written: '\ue145'
- only hand-written: '\uf090'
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

Pixels changed: **3.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 193.1, 269.7, 221.3] | [33.1, 193.5, 125.0, 221.7] | 144.7 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [334.1, 196.2, 378.3, 240.4] | [332.2, 195.0, 380.2, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 196.2, 326.1, 240.4] | [280.0, 195.0, 328.0, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 297.9, 269.7, 326.1] | [33.1, 298.3, 113.1, 326.5] | 156.6 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [281.9, 301.0, 326.1, 345.1] | [280.0, 299.8, 328.0, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 301.0, 378.3, 345.1] | [332.2, 299.8, 380.2, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 402.7, 269.7, 430.9] | [33.1, 403.0, 101.0, 431.2] | 168.7 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [334.1, 405.7, 378.3, 449.9] | [332.2, 404.6, 380.2, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 405.7, 326.1, 449.9] | [280.0, 404.6, 328.0, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 498.3, 201.5, 554.3] | [16.0, 499.8, 201.5, 555.8] | 1.5 |  |
| contacts-import | [209.5, 498.3, 395.4, 556.6] | [209.5, 498.7, 395.4, 557.0] | 0.4 |  |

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

Pixels changed: **2.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 452.2] | [16.0, 393.1, 395.4, 454.1] | 1.9 |  |
| home-settings | [17.1, 469.3, 394.3, 525.3] | [16.0, 470.1, 395.4, 526.1] | 1.1 |  |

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

Pixels changed: **8.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 777.9] | [16.0, 393.1, 395.4, 779.8] | 1.9 |  |
| home-settings | [17.1, 795.0, 394.3, 851.0] | [16.0, 795.8, 395.4, 851.8] | 1.1 |  |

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

Pixels changed: **4.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 757.7] | [16.0, 393.1, 395.4, 759.6] | 1.9 |  |
| home-settings | [17.1, 774.9, 394.3, 830.9] | [16.0, 775.6, 395.4, 831.6] | 1.1 |  |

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

Pixels changed: **5.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 753.9] | [16.0, 393.1, 395.4, 755.8] | 1.9 |  |
| home-settings | [17.1, 771.0, 394.3, 827.0] | [16.0, 771.8, 395.4, 827.8] | 1.1 |  |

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

Pixels changed: **4.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 346.7, 914.3] | [41.1, 909.3, 352.0, 914.3] | 5.3 |  |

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

Pixels changed: **4.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 243.8, 914.3] | [41.1, 909.3, 249.1, 914.3] | 5.3 |  |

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

Pixels changed: **4.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 336.4, 914.3] | [41.1, 909.3, 340.2, 914.3] | 3.8 |  |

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

Pixels changed: **4.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 329.1, 914.3] | [41.1, 909.3, 333.7, 914.3] | 4.6 |  |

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

Pixels changed: **5.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [158.1, 64.0, 253.3, 91.4] | [158.9, 64.0, 253.0, 97.1] | 5.7 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-add | [48.0, 402.7, 201.5, 461.3] | [48.0, 421.3, 201.5, 483.8] | 22.5 |  |
| contacts-empty-import | [209.5, 402.7, 363.4, 463.6] | [209.5, 420.2, 363.4, 485.0] | 21.4 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## large-text / contacts-list@extreme

![large-text contacts-list@extreme](large-text-contacts-list@extreme.webp)

Pixels changed: **25.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [158.1, 64.0, 253.3, 91.4] | [158.9, 64.0, 253.0, 97.1] | 5.7 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 221.0, 269.7, 249.9] | [33.1, 234.7, 269.7, 268.6] | 18.7 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [334.1, 226.3, 378.3, 270.5] | [332.2, 241.9, 380.2, 289.9] | 19.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 226.3, 326.1, 270.5] | [280.0, 241.9, 328.0, 289.9] | 19.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 329.9, 269.7, 358.9] | [33.1, 350.9, 269.7, 384.8] | 25.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [281.9, 335.2, 326.1, 379.4] | [280.0, 358.1, 328.0, 406.1] | 26.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 335.2, 378.3, 379.4] | [332.2, 358.1, 380.2, 406.1] | 26.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 438.9, 269.7, 467.8] | [33.1, 467.0, 269.7, 501.0] | 33.2 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [334.1, 444.2, 378.3, 488.4] | [332.2, 474.3, 380.2, 522.3] | 33.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 444.2, 326.1, 488.4] | [280.0, 474.3, 328.0, 522.3] | 33.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 547.8, 269.7, 576.8] | [33.1, 583.2, 269.7, 617.1] | 40.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-edit | [334.1, 553.1, 378.3, 597.3] | [332.2, 590.5, 380.2, 638.5] | 41.2 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [281.9, 553.1, 326.1, 597.3] | [280.0, 590.5, 328.0, 638.5] | 41.2 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 656.8, 269.7, 685.7] | [33.1, 699.4, 269.7, 733.3] | 47.6 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [281.9, 662.1, 326.1, 706.3] | [280.0, 706.7, 328.0, 754.7] | 48.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [334.1, 662.1, 378.3, 706.3] | [332.2, 706.7, 380.2, 754.7] | 48.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 765.7, 269.7, 794.7] | [33.1, 815.6, 269.7, 849.5] | 54.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-edit | [334.1, 771.0, 378.3, 815.2] | [332.2, 822.9, 380.2, 870.9] | 55.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-call | [281.9, 771.0, 326.1, 815.2] | [280.0, 822.9, 328.0, 870.9] | 55.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-name | [33.1, 874.7, 269.7, 903.6] | missing | | |
| contacts-item-6-edit | [334.1, 880.0, 378.3, 914.3] | missing | | |
| contacts-item-6-call | [281.9, 880.0, 326.1, 914.3] | missing | | |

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
- only hand-written: 'Contact number 6 with a rather long family name Featherstonehaugh-6'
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

## large-text / contacts-list@special

![large-text contacts-list@special](large-text-contacts-list@special.webp)

Pixels changed: **24.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [158.1, 64.0, 253.3, 91.4] | [158.9, 64.0, 253.0, 97.1] | 5.7 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 221.0, 269.7, 252.2] | [33.1, 234.7, 123.8, 268.6] | 145.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [334.1, 229.3, 378.3, 273.5] | [332.2, 242.3, 380.2, 290.3] | 16.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 229.3, 326.1, 273.5] | [280.0, 242.3, 328.0, 290.3] | 16.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 336.0, 269.7, 373.3] | [33.1, 351.6, 144.4, 387.8] | 125.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [281.9, 349.7, 326.1, 393.9] | [280.0, 362.7, 328.0, 410.7] | 16.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 349.7, 378.3, 393.9] | [332.2, 362.7, 380.2, 410.7] | 16.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 461.7, 269.7, 490.7] | [33.1, 475.4, 170.7, 509.3] | 99.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [334.1, 467.0, 378.3, 511.2] | [332.2, 482.7, 380.2, 530.7] | 19.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 467.0, 326.1, 511.2] | [280.0, 482.7, 328.0, 530.7] | 19.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 570.7, 269.7, 599.6] | [33.1, 591.6, 269.7, 625.5] | 25.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-edit | [334.1, 576.0, 378.3, 620.2] | [332.2, 598.9, 380.2, 646.9] | 26.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [281.9, 576.0, 326.1, 620.2] | [280.0, 598.9, 328.0, 646.9] | 26.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 679.6, 269.7, 708.6] | [33.1, 707.8, 182.9, 741.7] | 86.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [281.9, 685.0, 326.1, 729.1] | [280.0, 715.0, 328.0, 763.0] | 33.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [334.1, 685.0, 378.3, 729.1] | [332.2, 715.0, 380.2, 763.0] | 33.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 788.6, 269.7, 817.5] | [33.1, 824.0, 269.7, 857.9] | 40.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-edit | [334.1, 793.9, 378.3, 838.1] | [332.2, 831.2, 380.2, 879.2] | 41.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-call | [281.9, 793.9, 326.1, 838.1] | [280.0, 831.2, 328.0, 879.2] | 41.1 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 888.4, 201.5, 914.3] | missing | | |
| contacts-import | [209.5, 888.4, 395.4, 914.3] | missing | | |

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
- only hand-written: 'Add Contact'
- only hand-written: 'Import'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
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

Pixels changed: **16.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [158.1, 64.0, 253.3, 91.4] | [158.9, 64.0, 253.0, 97.1] | 5.7 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 221.0, 269.7, 249.9] | [33.1, 234.7, 142.5, 268.6] | 127.2 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [334.1, 226.3, 378.3, 270.5] | [332.2, 241.9, 380.2, 289.9] | 19.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 226.3, 326.1, 270.5] | [280.0, 241.9, 328.0, 289.9] | 19.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 329.9, 269.7, 358.9] | [33.1, 350.9, 128.4, 384.8] | 141.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [281.9, 335.2, 326.1, 379.4] | [280.0, 358.1, 328.0, 406.1] | 26.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 335.2, 378.3, 379.4] | [332.2, 358.1, 380.2, 406.1] | 26.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 438.9, 269.7, 467.8] | [33.1, 467.0, 113.9, 501.0] | 155.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [334.1, 444.2, 378.3, 488.4] | [332.2, 474.3, 380.2, 522.3] | 33.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 444.2, 326.1, 488.4] | [280.0, 474.3, 328.0, 522.3] | 33.9 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 538.7, 201.5, 597.3] | [16.0, 575.2, 201.5, 637.7] | 40.4 |  |
| contacts-import | [209.5, 538.7, 395.4, 599.6] | [209.5, 574.1, 395.4, 638.9] | 39.3 |  |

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

Pixels changed: **10.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 74.7, 395.4, 130.7] | 3.1 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 255.6] | [16.0, 157.3, 395.4, 269.7] | 14.1 |  |
| home-places | [211.8, 271.6, 395.4, 409.9] | [211.8, 285.7, 395.4, 430.9] | 21.0 |  |
| home-contacts | [16.0, 271.6, 199.6, 409.9] | [16.0, 285.7, 199.6, 430.9] | 21.0 |  |
| home-readout | [16.0, 425.9, 395.4, 489.5] | [16.0, 446.9, 395.4, 513.5] | 24.0 |  |
| home-settings | [17.1, 506.7, 394.3, 565.3] | [16.0, 529.5, 395.4, 592.0] | 26.7 |  |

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

Pixels changed: **18.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 74.7, 395.4, 130.7] | 3.1 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 255.6] | [16.0, 157.3, 395.4, 269.7] | 14.1 |  |
| home-places | [211.8, 271.6, 395.4, 409.9] | [211.8, 285.7, 395.4, 430.9] | 21.0 |  |
| home-contacts | [16.0, 271.6, 199.6, 409.9] | [16.0, 285.7, 199.6, 430.9] | 21.0 |  |
| home-readout | [16.0, 425.9, 395.4, 854.9] | [16.0, 446.9, 395.4, 910.9] | 56.0 |  |
| home-settings | [17.1, 872.0, 394.3, 914.3] | missing | | |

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

## large-text / home@special

![large-text home@special](large-text-home@special.webp)

Pixels changed: **15.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 74.7, 395.4, 130.7] | 3.1 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 255.6] | [16.0, 157.3, 395.4, 269.7] | 14.1 |  |
| home-places | [211.8, 271.6, 395.4, 409.9] | [211.8, 285.7, 395.4, 430.9] | 21.0 |  |
| home-contacts | [16.0, 271.6, 199.6, 409.9] | [16.0, 285.7, 199.6, 430.9] | 21.0 |  |
| home-readout | [16.0, 425.9, 395.4, 867.0] | [16.0, 446.9, 395.4, 914.3] | 47.3 |  |
| home-settings | [17.1, 884.2, 394.3, 914.3] | missing | | |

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

Pixels changed: **16.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 74.7, 395.4, 130.7] | 3.1 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 255.6] | [16.0, 157.3, 395.4, 269.7] | 14.1 |  |
| home-places | [211.8, 271.6, 395.4, 409.9] | [211.8, 285.7, 395.4, 430.9] | 21.0 |  |
| home-contacts | [16.0, 271.6, 199.6, 409.9] | [16.0, 285.7, 199.6, 430.9] | 21.0 |  |
| home-readout | [16.0, 425.9, 395.4, 854.9] | [16.0, 446.9, 395.4, 910.9] | 56.0 |  |
| home-settings | [17.1, 872.0, 394.3, 914.3] | missing | | |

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

## large-text / settings@empty

![large-text settings@empty](large-text-settings@empty.webp)

Pixels changed: **16.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [161.9, 64.0, 249.9, 91.4] | [162.3, 64.0, 249.1, 97.1] | 5.7 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 227.0, 370.3, 320.0] | [268.6, 236.6, 370.3, 336.4] | 16.4 |  |
| settings-theme-system | [41.1, 227.0, 142.5, 320.0] | [41.1, 236.6, 142.5, 336.4] | 16.4 |  |
| settings-theme-light | [154.7, 227.0, 256.4, 320.0] | [154.7, 236.6, 256.4, 336.4] | 16.4 |  |
| settings-delete-account | [41.1, 544.8, 370.3, 599.6] | [41.1, 576.4, 370.3, 635.0] | 35.4 |  |
| settings-version | [41.1, 761.1, 370.3, 828.6] | [41.1, 802.7, 370.3, 876.2] | 47.6 |  |
| settings-version-value | [41.1, 792.8, 129.1, 819.4] | [41.1, 836.6, 127.6, 867.0] | 47.6 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## large-text / settings@extreme

![large-text settings@extreme](large-text-settings@extreme.webp)

Pixels changed: **16.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [161.9, 64.0, 249.9, 91.4] | [162.3, 64.0, 249.1, 97.1] | 5.7 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 227.0, 370.3, 320.0] | [268.6, 236.6, 370.3, 336.4] | 16.4 |  |
| settings-theme-system | [41.1, 227.0, 142.5, 320.0] | [41.1, 236.6, 142.5, 336.4] | 16.4 |  |
| settings-theme-light | [154.7, 227.0, 256.4, 320.0] | [154.7, 236.6, 256.4, 336.4] | 16.4 |  |
| settings-delete-account | [41.1, 544.8, 370.3, 599.6] | [41.1, 576.4, 370.3, 635.0] | 35.4 |  |
| settings-version | [41.1, 761.1, 370.3, 828.6] | [41.1, 802.7, 370.3, 876.2] | 47.6 |  |
| settings-version-value | [41.1, 792.8, 129.1, 819.4] | [41.1, 836.6, 127.6, 867.0] | 47.6 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## large-text / settings@special

![large-text settings@special](large-text-settings@special.webp)

Pixels changed: **16.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [161.9, 64.0, 249.9, 91.4] | [162.3, 64.0, 249.1, 97.1] | 5.7 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 227.0, 370.3, 320.0] | [268.6, 236.6, 370.3, 336.4] | 16.4 |  |
| settings-theme-system | [41.1, 227.0, 142.5, 320.0] | [41.1, 236.6, 142.5, 336.4] | 16.4 |  |
| settings-theme-light | [154.7, 227.0, 256.4, 320.0] | [154.7, 236.6, 256.4, 336.4] | 16.4 |  |
| settings-delete-account | [41.1, 544.8, 370.3, 599.6] | [41.1, 576.4, 370.3, 635.0] | 35.4 |  |
| settings-version | [41.1, 761.1, 370.3, 828.6] | [41.1, 802.7, 370.3, 876.2] | 47.6 |  |
| settings-version-value | [41.1, 792.8, 129.1, 819.4] | [41.1, 836.6, 127.6, 867.0] | 47.6 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## large-text / settings@typical

![large-text settings@typical](large-text-settings@typical.webp)

Pixels changed: **16.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [161.9, 64.0, 249.9, 91.4] | [162.3, 64.0, 249.1, 97.1] | 5.7 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 56.8, 58.3, 104.8] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 227.0, 370.3, 320.0] | [268.6, 236.6, 370.3, 336.4] | 16.4 |  |
| settings-theme-system | [41.1, 227.0, 142.5, 320.0] | [41.1, 236.6, 142.5, 336.4] | 16.4 |  |
| settings-theme-light | [154.7, 227.0, 256.4, 320.0] | [154.7, 236.6, 256.4, 336.4] | 16.4 |  |
| settings-delete-account | [41.1, 544.8, 370.3, 599.6] | [41.1, 576.4, 370.3, 635.0] | 35.4 |  |
| settings-version | [41.1, 761.1, 370.3, 828.6] | [41.1, 802.7, 370.3, 876.2] | 47.6 |  |
| settings-version-value | [41.1, 792.8, 129.1, 819.4] | [41.1, 836.6, 127.6, 867.0] | 47.6 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Theme'
- only twinui: 'Back'

## light / contacts-list@empty

![light contacts-list@empty](light-contacts-list@empty.webp)

Pixels changed: **1.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-add | [48.0, 372.6, 201.5, 428.6] | [48.0, 374.5, 201.5, 430.5] | 1.9 |  |
| contacts-empty-import | [209.5, 372.6, 363.4, 430.9] | [209.5, 373.3, 363.4, 431.6] | 0.7 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## light / contacts-list@extreme

![light contacts-list@extreme](light-contacts-list@extreme.webp)

Pixels changed: **9.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 193.1, 269.7, 221.3] | [33.1, 193.5, 269.7, 221.7] | 0.4 |  |
| contacts-item-0-edit | [334.1, 196.2, 378.3, 240.4] | [332.2, 195.0, 380.2, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 196.2, 326.1, 240.4] | [280.0, 195.0, 328.0, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 297.9, 269.7, 326.1] | [33.1, 298.3, 269.7, 326.5] | 0.4 |  |
| contacts-item-1-call | [281.9, 301.0, 326.1, 345.1] | [280.0, 299.8, 328.0, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 301.0, 378.3, 345.1] | [332.2, 299.8, 380.2, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 402.7, 269.7, 430.9] | [33.1, 403.0, 269.7, 431.2] | 0.3 |  |
| contacts-item-2-edit | [334.1, 405.7, 378.3, 449.9] | [332.2, 404.6, 380.2, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 405.7, 326.1, 449.9] | [280.0, 404.6, 328.0, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 507.4, 269.7, 535.6] | [33.1, 507.8, 269.7, 536.0] | 0.4 |  |
| contacts-item-3-edit | [334.1, 510.5, 378.3, 554.7] | [332.2, 509.3, 380.2, 557.3] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [281.9, 510.5, 326.1, 554.7] | [280.0, 509.3, 328.0, 557.3] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 612.2, 269.7, 640.4] | [33.1, 612.6, 269.7, 640.8] | 0.4 |  |
| contacts-item-4-call | [281.9, 615.2, 326.1, 659.4] | [280.0, 614.1, 328.0, 662.1] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [334.1, 615.2, 378.3, 659.4] | [332.2, 614.1, 380.2, 662.1] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 717.0, 269.7, 745.1] | [33.1, 717.3, 269.7, 745.5] | 0.4 |  |
| contacts-item-5-edit | [334.1, 720.0, 378.3, 764.2] | [332.2, 718.9, 380.2, 766.9] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-call | [281.9, 720.0, 326.1, 764.2] | [280.0, 718.9, 328.0, 766.9] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-name | [33.1, 821.7, 269.7, 849.9] | [33.1, 822.1, 269.7, 850.3] | 0.4 |  |
| contacts-item-6-edit | [334.1, 824.8, 378.3, 869.0] | [332.2, 823.6, 380.2, 871.6] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-6-call | [281.9, 824.8, 326.1, 869.0] | [280.0, 823.6, 328.0, 871.6] | 2.6 | touch target: 48 dp around the 44 dp circle |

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
- only hand-written: '\ue0cd'
- only hand-written: '\ue3c9'
- only hand-written: '\ue86c'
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
- only twinui: 'Call'
- only twinui: 'Edit'

## light / contacts-list@special

![light contacts-list@special](light-contacts-list@special.webp)

Pixels changed: **9.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 193.1, 269.7, 221.3] | [33.1, 193.5, 109.3, 221.7] | 160.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [334.1, 197.0, 378.3, 241.1] | [332.2, 195.0, 380.2, 243.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 197.0, 326.1, 241.1] | [280.0, 195.0, 328.0, 243.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 299.4, 269.7, 330.7] | [33.1, 298.7, 126.9, 329.1] | 142.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [281.9, 306.3, 326.1, 350.5] | [280.0, 303.2, 328.0, 351.2] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 306.3, 378.3, 350.5] | [332.2, 303.2, 380.2, 351.2] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 411.8, 269.7, 440.0] | [33.1, 409.5, 148.2, 437.7] | 121.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [334.1, 414.9, 378.3, 459.0] | [332.2, 411.0, 380.2, 459.0] | 3.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 414.9, 326.1, 459.0] | [280.0, 411.0, 328.0, 459.0] | 3.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 516.6, 269.7, 544.8] | [33.1, 514.3, 269.7, 542.5] | 2.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-edit | [334.1, 519.6, 378.3, 563.8] | [332.2, 515.8, 380.2, 563.8] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [281.9, 519.6, 326.1, 563.8] | [280.0, 515.8, 328.0, 563.8] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 621.3, 269.7, 649.5] | [33.1, 619.0, 158.9, 647.2] | 110.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [281.9, 624.4, 326.1, 668.6] | [280.0, 620.6, 328.0, 668.6] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [334.1, 624.4, 378.3, 668.6] | [332.2, 620.6, 380.2, 668.6] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 726.1, 269.7, 754.3] | [33.1, 723.8, 269.7, 752.0] | 2.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-edit | [334.1, 729.1, 378.3, 773.3] | [332.2, 725.3, 380.2, 773.3] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-call | [281.9, 729.1, 326.1, 773.3] | [280.0, 725.3, 328.0, 773.3] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 821.7, 201.5, 877.7] | [16.0, 820.6, 201.5, 876.6] | 1.1 |  |
| contacts-import | [209.5, 821.7, 395.4, 880.0] | [209.5, 819.4, 395.4, 877.7] | 2.3 |  |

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
- only hand-written: '\ue145'
- only hand-written: '\uf090'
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

Pixels changed: **3.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [165.0, 64.0, 246.5, 91.4] | [166.1, 64.0, 245.3, 92.2] | 1.2 |  |
| contacts-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 193.1, 269.7, 221.3] | [33.1, 193.5, 125.0, 221.7] | 144.7 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [334.1, 196.2, 378.3, 240.4] | [332.2, 195.0, 380.2, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [281.9, 196.2, 326.1, 240.4] | [280.0, 195.0, 328.0, 243.0] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 297.9, 269.7, 326.1] | [33.1, 298.3, 113.1, 326.5] | 156.6 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-call | [281.9, 301.0, 326.1, 345.1] | [280.0, 299.8, 328.0, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-edit | [334.1, 301.0, 378.3, 345.1] | [332.2, 299.8, 380.2, 347.8] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 402.7, 269.7, 430.9] | [33.1, 403.0, 101.0, 431.2] | 168.7 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [334.1, 405.7, 378.3, 449.9] | [332.2, 404.6, 380.2, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [281.9, 405.7, 326.1, 449.9] | [280.0, 404.6, 328.0, 452.6] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 498.3, 201.5, 554.3] | [16.0, 499.8, 201.5, 555.8] | 1.5 |  |
| contacts-import | [209.5, 498.3, 395.4, 556.6] | [209.5, 498.7, 395.4, 557.0] | 0.4 |  |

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

Pixels changed: **2.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 452.2] | [16.0, 393.1, 395.4, 454.1] | 1.9 |  |
| home-settings | [17.1, 469.3, 394.3, 525.3] | [16.0, 470.1, 395.4, 526.1] | 1.1 |  |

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

Pixels changed: **8.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 777.9] | [16.0, 393.1, 395.4, 779.8] | 1.9 |  |
| home-settings | [17.1, 795.0, 394.3, 851.0] | [16.0, 795.8, 395.4, 851.8] | 1.1 |  |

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

Pixels changed: **5.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 757.7] | [16.0, 393.1, 395.4, 759.6] | 1.9 |  |
| home-settings | [17.1, 774.9, 394.3, 830.9] | [16.0, 775.6, 395.4, 831.6] | 1.1 |  |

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

Pixels changed: **6.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |  |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |  |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |  |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |  |
| home-readout | [16.0, 392.0, 395.4, 753.9] | [16.0, 393.1, 395.4, 755.8] | 1.9 |  |
| home-settings | [17.1, 771.0, 394.3, 827.0] | [16.0, 771.8, 395.4, 827.8] | 1.1 |  |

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

Pixels changed: **5.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 346.7, 914.3] | [41.1, 909.3, 352.0, 914.3] | 5.3 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@extreme

![light settings@extreme](light-settings@extreme.webp)

Pixels changed: **5.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 243.8, 914.3] | [41.1, 909.3, 249.1, 914.3] | 5.3 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@special

![light settings@special](light-settings@special.webp)

Pixels changed: **5.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 336.4, 914.3] | [41.1, 909.3, 340.2, 914.3] | 3.8 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@typical

![light settings@typical](light-settings@typical.webp)

Pixels changed: **5.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [168.0, 64.0, 243.4, 91.4] | [168.8, 64.0, 242.7, 92.2] | 0.8 |  |
| settings-back | [12.2, 66.7, 56.4, 88.8] | [10.3, 54.1, 58.3, 102.1] | 13.3 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-dark | [268.6, 219.8, 370.3, 307.4] | [268.6, 220.6, 370.3, 308.6] | 1.2 |  |
| settings-theme-system | [41.1, 219.8, 142.5, 307.4] | [41.1, 220.6, 142.5, 308.6] | 1.2 |  |
| settings-theme-light | [154.7, 219.8, 256.4, 307.4] | [154.7, 220.6, 256.4, 308.6] | 1.2 |  |
| settings-delete-account | [41.1, 493.0, 370.3, 545.1] | [41.1, 494.1, 370.3, 546.3] | 1.2 |  |
| settings-version | [41.1, 696.0, 370.3, 757.3] | [41.1, 697.1, 370.3, 758.5] | 1.2 |  |
| settings-version-value | [41.1, 724.2, 109.7, 748.2] | [41.1, 725.3, 110.1, 749.3] | 1.1 |  |
| settings-device-id | [41.1, 880.0, 370.3, 914.3] | [41.1, 881.1, 370.3, 914.3] | 1.1 |  |
| settings-device-id-value | [41.1, 908.2, 329.1, 914.3] | [41.1, 909.3, 333.7, 914.3] | 4.6 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

