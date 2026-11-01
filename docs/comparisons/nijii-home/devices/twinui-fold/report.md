# UI diff: hand-written vs twinui

hand-written: `/home/jqwop/github/twinui/target/ui-diff/before-twinui-fold`  
twinui: `/home/jqwop/github/twinui/target/ui-diff/now-twinui-fold`

| mode / state | pixels changed | worst bounds Δ (dp) | accepted IDs | TalkBack differs |
|---|---|---|---|---|
| dark / contacts-list@empty | 1.1% | 1.9 | 1 | yes |
| dark / contacts-list@extreme | 8.2% | 1.2 | 19 | yes |
| dark / contacts-list@special | 4.9% | inf | 16 | yes |
| dark / contacts-list@typical | 2.4% | 1.5 | 10 | yes |
| dark / home@empty | 2.0% | 1.9 | 0 | yes |
| dark / home@extreme | 7.8% | 1.1 | 0 | yes |
| dark / home@special | 3.1% | 1.9 | 0 | yes |
| dark / home@typical | 3.7% | 1.9 | 0 | yes |
| dark / settings@empty | 3.2% | 1.2 | 1 | yes |
| dark / settings@extreme | 3.2% | 1.2 | 1 | yes |
| dark / settings@special | 3.2% | 1.2 | 1 | yes |
| dark / settings@typical | 3.2% | 1.2 | 1 | yes |
| large-text / contacts-list@empty | 4.9% | 18.7 | 1 | yes |
| large-text / contacts-list@extreme | 21.1% | 5.7 | 16 | yes |
| large-text / contacts-list@special | 13.0% | 5.7 | 16 | yes |
| large-text / contacts-list@typical | 14.1% | 38.1 | 10 | yes |
| large-text / home@empty | 9.1% | 24.4 | 0 | yes |
| large-text / home@extreme | 15.2% | 18.6 | 0 | yes |
| large-text / home@special | 10.7% | 18.6 | 0 | yes |
| large-text / home@typical | 11.6% | 18.6 | 0 | yes |
| large-text / settings@empty | 15.9% | inf | 1 | yes |
| large-text / settings@extreme | 15.9% | inf | 1 | yes |
| large-text / settings@special | 15.9% | inf | 1 | yes |
| large-text / settings@typical | 15.9% | inf | 1 | yes |
| light / contacts-list@empty | 1.2% | 1.9 | 1 | yes |
| light / contacts-list@extreme | 9.0% | 1.2 | 19 | yes |
| light / contacts-list@special | 6.0% | inf | 16 | yes |
| light / contacts-list@typical | 3.0% | 1.5 | 10 | yes |
| light / home@empty | 2.8% | 1.9 | 0 | yes |
| light / home@extreme | 8.2% | 1.1 | 0 | yes |
| light / home@special | 3.8% | 1.9 | 0 | yes |
| light / home@typical | 4.6% | 1.9 | 0 | yes |
| light / settings@empty | 4.6% | 1.2 | 1 | yes |
| light / settings@extreme | 4.6% | 1.2 | 1 | yes |
| light / settings@special | 4.6% | 1.2 | 1 | yes |
| light / settings@typical | 4.6% | 1.2 | 1 | yes |

## dark / contacts-list@empty

![dark contacts-list@empty](dark-contacts-list@empty.webp)

Pixels changed: **1.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-import | [424.4, 349.0, 793.1, 407.2] | [424.4, 349.7, 793.1, 408.0] | 0.8 |  |
| contacts-empty-add | [48.0, 349.0, 416.4, 405.0] | [48.0, 350.9, 416.4, 406.9] | 1.9 |  |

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
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 169.5, 699.4, 197.7] | [33.1, 169.9, 601.5, 198.1] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 172.6, 808.0, 216.8] | [761.9, 171.4, 809.9, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 172.6, 755.8, 216.8] | [709.7, 171.4, 757.7, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 274.3, 699.4, 302.5] | [33.1, 274.7, 601.5, 302.9] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 277.3, 808.0, 321.5] | [761.9, 276.2, 809.9, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 277.3, 755.8, 321.5] | [709.7, 276.2, 757.7, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 379.0, 699.4, 407.2] | [33.1, 379.4, 601.5, 407.6] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [711.6, 382.1, 755.8, 426.3] | [709.7, 381.0, 757.7, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [763.8, 382.1, 808.0, 426.3] | [761.9, 381.0, 809.9, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 483.8, 699.4, 512.0] | [33.1, 484.2, 601.5, 512.4] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [711.6, 486.9, 755.8, 531.0] | [709.7, 485.7, 757.7, 533.7] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [763.8, 486.9, 808.0, 531.0] | [761.9, 485.7, 809.9, 533.7] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 588.6, 699.4, 616.8] | [33.1, 589.0, 601.5, 617.1] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-edit | [763.8, 591.6, 808.0, 635.8] | [761.9, 590.5, 809.9, 638.5] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-call | [711.6, 591.6, 755.8, 635.8] | [709.7, 590.5, 757.7, 638.5] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 693.3, 699.4, 701.0] | [33.1, 693.7, 601.5, 701.0] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [711.6, 696.4, 755.8, 701.0] | [709.7, 695.2, 757.7, 701.0] | 1.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [763.8, 696.4, 808.0, 701.0] | [761.9, 695.2, 809.9, 701.0] | 1.9 | touch target: 48 dp around the 44 dp circle |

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

## dark / contacts-list@special

![dark contacts-list@special](dark-contacts-list@special.webp)

Pixels changed: **4.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 169.5, 699.4, 197.7] | [33.1, 169.9, 109.3, 198.1] | 590.1 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 173.3, 808.0, 217.5] | [761.9, 171.4, 809.9, 219.4] | 1.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 173.3, 755.8, 217.5] | [709.7, 171.4, 757.7, 219.4] | 1.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 275.8, 699.4, 307.0] | [33.1, 275.0, 126.9, 305.5] | 572.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 282.7, 808.0, 326.9] | [761.9, 279.6, 809.9, 327.6] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 282.7, 755.8, 326.9] | [709.7, 279.6, 757.7, 327.6] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 388.2, 699.4, 416.4] | [33.1, 385.9, 148.2, 414.1] | 551.2 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [763.8, 391.2, 808.0, 435.4] | [761.9, 387.4, 809.9, 435.4] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [711.6, 391.2, 755.8, 435.4] | [709.7, 387.4, 757.7, 435.4] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 493.0, 699.4, 521.1] | [33.1, 490.7, 302.5, 518.9] | 396.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [711.6, 496.0, 755.8, 540.2] | [709.7, 492.2, 757.7, 540.2] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [763.8, 496.0, 808.0, 540.2] | [761.9, 492.2, 809.9, 540.2] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 597.7, 699.4, 625.9] | [33.1, 595.4, 158.9, 623.6] | 540.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-edit | [763.8, 600.8, 808.0, 645.0] | [761.9, 597.0, 809.9, 645.0] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-call | [711.6, 600.8, 755.8, 645.0] | [709.7, 597.0, 757.7, 645.0] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | missing | [33.1, 700.2, 274.7, 701.0] | | |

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
- only twinui: '   leading and trailing spaces   '

## dark / contacts-list@typical

![dark contacts-list@typical](dark-contacts-list@typical.webp)

Pixels changed: **2.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 169.5, 699.4, 197.7] | [33.1, 169.9, 125.0, 198.1] | 574.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 172.6, 808.0, 216.8] | [761.9, 171.4, 809.9, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 172.6, 755.8, 216.8] | [709.7, 171.4, 757.7, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 274.3, 699.4, 302.5] | [33.1, 274.7, 113.1, 302.9] | 586.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 277.3, 808.0, 321.5] | [761.9, 276.2, 809.9, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 277.3, 755.8, 321.5] | [709.7, 276.2, 757.7, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 379.0, 699.4, 407.2] | [33.1, 379.4, 101.0, 407.6] | 598.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [763.8, 382.1, 808.0, 426.3] | [761.9, 381.0, 809.9, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [711.6, 382.1, 755.8, 426.3] | [709.7, 381.0, 757.7, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 474.7, 416.4, 530.7] | [16.0, 476.2, 416.4, 532.2] | 1.5 |  |
| contacts-import | [424.4, 474.7, 825.1, 533.0] | [424.4, 475.0, 825.1, 533.3] | 0.3 |  |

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

Pixels changed: **2.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 428.6] | [16.0, 369.5, 825.1, 430.5] | 1.9 |  |
| home-settings | [17.1, 445.7, 824.0, 501.7] | [16.0, 446.5, 825.1, 502.5] | 1.1 |  |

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

Pixels changed: **7.8%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 701.0] | [16.0, 369.5, 825.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## dark / home@special

![dark home@special](dark-home@special.webp)

Pixels changed: **3.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 686.1] | [16.0, 369.5, 825.1, 688.0] | 1.9 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## dark / home@typical

![dark home@typical](dark-home@typical.webp)

Pixels changed: **3.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 658.3] | [16.0, 369.5, 825.1, 660.2] | 1.9 |  |
| home-settings | [17.1, 675.4, 824.0, 701.0] | [16.0, 676.2, 825.1, 701.0] | 1.1 |  |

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

Pixels changed: **3.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## dark / settings@extreme

![dark settings@extreme](dark-settings@extreme.webp)

Pixels changed: **3.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## dark / settings@special

![dark settings@special](dark-settings@special.webp)

Pixels changed: **3.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## dark / settings@typical

![dark settings@typical](dark-settings@typical.webp)

Pixels changed: **3.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## large-text / contacts-list@empty

![large-text contacts-list@empty](large-text-contacts-list@empty.webp)

Pixels changed: **4.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [373.0, 40.4, 468.2, 67.8] | [373.7, 40.4, 467.8, 73.5] | 5.7 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-import | [424.4, 352.4, 793.1, 413.3] | [424.4, 366.1, 793.1, 430.9] | 17.6 |  |
| contacts-empty-add | [48.0, 352.4, 416.4, 411.0] | [48.0, 367.2, 416.4, 429.7] | 18.7 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## large-text / contacts-list@extreme

![large-text contacts-list@extreme](large-text-contacts-list@extreme.webp)

Pixels changed: **21.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [373.0, 40.4, 468.2, 67.8] | [373.7, 40.4, 467.8, 73.5] | 5.7 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 175.6, 699.4, 204.6] | [33.1, 187.0, 699.4, 221.0] | 16.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 181.0, 808.0, 225.1] | [761.9, 194.3, 809.9, 242.3] | 17.2 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 181.0, 755.8, 225.1] | [709.7, 194.3, 757.7, 242.3] | 17.2 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 284.6, 699.4, 313.5] | [33.1, 303.2, 699.4, 337.1] | 23.6 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 289.9, 808.0, 334.1] | [761.9, 310.5, 809.9, 358.5] | 24.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 289.9, 755.8, 334.1] | [709.7, 310.5, 757.7, 358.5] | 24.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 393.5, 699.4, 422.5] | [33.1, 419.4, 699.4, 453.3] | 30.8 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [763.8, 398.9, 808.0, 443.0] | [761.9, 426.7, 809.9, 474.7] | 31.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [711.6, 398.9, 755.8, 443.0] | [709.7, 426.7, 757.7, 474.7] | 31.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 502.5, 699.4, 531.4] | [33.1, 535.6, 699.4, 569.5] | 38.1 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [711.6, 507.8, 755.8, 552.0] | [709.7, 542.9, 757.7, 590.9] | 38.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [763.8, 507.8, 808.0, 552.0] | [761.9, 542.9, 809.9, 590.9] | 38.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 611.4, 699.4, 640.4] | [33.1, 651.8, 699.4, 685.7] | 45.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-edit | [763.8, 616.8, 808.0, 661.0] | [761.9, 659.0, 809.9, 701.0] | 42.2 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-call | [711.6, 616.8, 755.8, 661.0] | [709.7, 659.0, 757.7, 701.0] | 42.2 | touch target: 48 dp around the 44 dp circle |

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

## large-text / contacts-list@special

![large-text contacts-list@special](large-text-contacts-list@special.webp)

Pixels changed: **13.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [373.0, 40.4, 468.2, 67.8] | [373.7, 40.4, 467.8, 73.5] | 5.7 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 175.6, 699.4, 206.9] | [33.1, 187.0, 123.8, 221.0] | 575.6 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 184.0, 808.0, 228.2] | [761.9, 194.7, 809.9, 242.7] | 14.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 184.0, 755.8, 228.2] | [709.7, 194.7, 757.7, 242.7] | 14.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 290.7, 699.4, 328.0] | [33.1, 304.0, 144.4, 340.2] | 555.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 304.4, 808.0, 348.6] | [761.9, 315.0, 809.9, 363.0] | 14.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 304.4, 755.8, 348.6] | [709.7, 315.0, 757.7, 363.0] | 14.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 416.4, 699.4, 445.3] | [33.1, 427.8, 170.7, 461.7] | 528.7 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [763.8, 421.7, 808.0, 465.9] | [761.9, 435.0, 809.9, 483.0] | 17.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [711.6, 421.7, 755.8, 465.9] | [709.7, 435.0, 757.7, 483.0] | 17.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 525.3, 699.4, 554.3] | [33.1, 544.0, 354.3, 577.9] | 345.1 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [711.6, 530.7, 755.8, 574.9] | [709.7, 551.2, 757.7, 599.2] | 24.3 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [763.8, 530.7, 808.0, 574.9] | [761.9, 551.2, 809.9, 599.2] | 24.3 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 634.3, 699.4, 663.2] | [33.1, 660.2, 182.9, 694.1] | 516.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-edit | [763.8, 639.6, 808.0, 683.8] | [761.9, 667.4, 809.9, 701.0] | 27.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-call | [711.6, 639.6, 755.8, 683.8] | [709.7, 667.4, 757.7, 701.0] | 27.8 | touch target: 48 dp around the 44 dp circle |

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

## large-text / contacts-list@typical

![large-text contacts-list@typical](large-text-contacts-list@typical.webp)

Pixels changed: **14.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [373.0, 40.4, 468.2, 67.8] | [373.7, 40.4, 467.8, 73.5] | 5.7 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 175.6, 699.4, 204.6] | [33.1, 187.0, 142.5, 221.0] | 556.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 181.0, 808.0, 225.1] | [761.9, 194.3, 809.9, 242.3] | 17.2 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 181.0, 755.8, 225.1] | [709.7, 194.3, 757.7, 242.3] | 17.2 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 284.6, 699.4, 313.5] | [33.1, 303.2, 128.4, 337.1] | 571.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 289.9, 808.0, 334.1] | [761.9, 310.5, 809.9, 358.5] | 24.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 289.9, 755.8, 334.1] | [709.7, 310.5, 757.7, 358.5] | 24.4 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 393.5, 699.4, 422.5] | [33.1, 419.4, 113.9, 453.3] | 585.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [763.8, 398.9, 808.0, 443.0] | [761.9, 426.7, 809.9, 474.7] | 31.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [711.6, 398.9, 755.8, 443.0] | [709.7, 426.7, 757.7, 474.7] | 31.7 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 493.3, 416.4, 552.0] | [16.0, 527.6, 416.4, 590.1] | 38.1 |  |
| contacts-import | [424.4, 493.3, 825.1, 554.3] | [424.4, 526.5, 825.1, 591.2] | 36.9 |  |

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

Pixels changed: **9.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 51.0, 825.1, 107.0] | 3.0 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 210.3] | [16.0, 133.7, 825.1, 222.1] | 11.8 |  |
| home-contacts | [16.0, 226.3, 414.5, 364.6] | [16.0, 238.1, 414.5, 383.2] | 18.6 |  |
| home-places | [426.7, 226.3, 825.1, 364.6] | [426.7, 238.1, 825.1, 383.2] | 18.6 |  |
| home-readout | [16.0, 380.6, 825.1, 444.2] | [16.0, 399.2, 825.1, 465.9] | 21.7 |  |
| home-settings | [17.1, 461.3, 824.0, 520.0] | [16.0, 481.9, 825.1, 544.4] | 24.4 |  |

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

Pixels changed: **15.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 51.0, 825.1, 107.0] | 3.0 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 210.3] | [16.0, 133.7, 825.1, 222.1] | 11.8 |  |
| home-contacts | [16.0, 226.3, 414.5, 364.6] | [16.0, 238.1, 414.5, 383.2] | 18.6 |  |
| home-places | [426.7, 226.3, 825.1, 364.6] | [426.7, 238.1, 825.1, 383.2] | 18.6 |  |
| home-readout | [16.0, 380.6, 825.1, 701.0] | [16.0, 399.2, 825.1, 701.0] | 18.6 |  |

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

Pixels changed: **10.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 51.0, 825.1, 107.0] | 3.0 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 210.3] | [16.0, 133.7, 825.1, 222.1] | 11.8 |  |
| home-contacts | [16.0, 226.3, 414.5, 364.6] | [16.0, 238.1, 414.5, 383.2] | 18.6 |  |
| home-places | [426.7, 226.3, 825.1, 364.6] | [426.7, 238.1, 825.1, 383.2] | 18.6 |  |
| home-readout | [16.0, 380.6, 825.1, 701.0] | [16.0, 399.2, 825.1, 701.0] | 18.6 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: 'DE-ESCALATION'
- only hand-written: 'مرحبا، تحدث ببطء — mixed RTL and LTR text'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## large-text / home@typical

![large-text home@typical](large-text-home@typical.webp)

Pixels changed: **11.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 51.0, 825.1, 107.0] | 3.0 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 210.3] | [16.0, 133.7, 825.1, 222.1] | 11.8 |  |
| home-contacts | [16.0, 226.3, 414.5, 364.6] | [16.0, 238.1, 414.5, 383.2] | 18.6 |  |
| home-places | [426.7, 226.3, 825.1, 364.6] | [426.7, 238.1, 825.1, 383.2] | 18.6 |  |
| home-readout | [16.0, 380.6, 825.1, 701.0] | [16.0, 399.2, 825.1, 701.0] | 18.6 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## large-text / settings@empty

![large-text settings@empty](large-text-settings@empty.webp)

Pixels changed: **15.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [376.8, 40.4, 464.8, 67.8] | [377.1, 40.4, 464.0, 73.5] | 5.7 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 203.4, 542.9, 296.4] | [297.9, 213.0, 542.9, 312.8] | 16.4 |  |
| settings-theme-system | [41.1, 203.4, 285.7, 296.4] | [41.1, 213.0, 285.7, 312.8] | 16.4 |  |
| settings-theme-dark | [555.0, 203.4, 800.0, 296.4] | [555.0, 213.0, 800.0, 312.8] | 16.4 |  |
| settings-delete-account | [41.1, 467.8, 800.0, 522.7] | [41.1, 491.8, 800.0, 550.5] | 27.8 |  |
| settings-version | [41.1, 684.2, 800.0, 701.0] | missing | | |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Version'
- only twinui: 'Back'

## large-text / settings@extreme

![large-text settings@extreme](large-text-settings@extreme.webp)

Pixels changed: **15.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [376.8, 40.4, 464.8, 67.8] | [377.1, 40.4, 464.0, 73.5] | 5.7 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 203.4, 542.9, 296.4] | [297.9, 213.0, 542.9, 312.8] | 16.4 |  |
| settings-theme-system | [41.1, 203.4, 285.7, 296.4] | [41.1, 213.0, 285.7, 312.8] | 16.4 |  |
| settings-theme-dark | [555.0, 203.4, 800.0, 296.4] | [555.0, 213.0, 800.0, 312.8] | 16.4 |  |
| settings-delete-account | [41.1, 467.8, 800.0, 522.7] | [41.1, 491.8, 800.0, 550.5] | 27.8 |  |
| settings-version | [41.1, 684.2, 800.0, 701.0] | missing | | |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Version'
- only twinui: 'Back'

## large-text / settings@special

![large-text settings@special](large-text-settings@special.webp)

Pixels changed: **15.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [376.8, 40.4, 464.8, 67.8] | [377.1, 40.4, 464.0, 73.5] | 5.7 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 203.4, 542.9, 296.4] | [297.9, 213.0, 542.9, 312.8] | 16.4 |  |
| settings-theme-system | [41.1, 203.4, 285.7, 296.4] | [41.1, 213.0, 285.7, 312.8] | 16.4 |  |
| settings-theme-dark | [555.0, 203.4, 800.0, 296.4] | [555.0, 213.0, 800.0, 312.8] | 16.4 |  |
| settings-delete-account | [41.1, 467.8, 800.0, 522.7] | [41.1, 491.8, 800.0, 550.5] | 27.8 |  |
| settings-version | [41.1, 684.2, 800.0, 701.0] | missing | | |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Version'
- only twinui: 'Back'

## large-text / settings@typical

![large-text settings@typical](large-text-settings@typical.webp)

Pixels changed: **15.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [376.8, 40.4, 464.8, 67.8] | [377.1, 40.4, 464.0, 73.5] | 5.7 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 33.1, 58.3, 81.1] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 203.4, 542.9, 296.4] | [297.9, 213.0, 542.9, 312.8] | 16.4 |  |
| settings-theme-system | [41.1, 203.4, 285.7, 296.4] | [41.1, 213.0, 285.7, 312.8] | 16.4 |  |
| settings-theme-dark | [555.0, 203.4, 800.0, 296.4] | [555.0, 213.0, 800.0, 312.8] | 16.4 |  |
| settings-delete-account | [41.1, 467.8, 800.0, 522.7] | [41.1, 491.8, 800.0, 550.5] | 27.8 |  |
| settings-version | [41.1, 684.2, 800.0, 701.0] | missing | | |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only hand-written: 'Version'
- only twinui: 'Back'

## light / contacts-list@empty

![light contacts-list@empty](light-contacts-list@empty.webp)

Pixels changed: **1.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-import | [424.4, 349.0, 793.1, 407.2] | [424.4, 349.7, 793.1, 408.0] | 0.8 |  |
| contacts-empty-add | [48.0, 349.0, 416.4, 405.0] | [48.0, 350.9, 416.4, 406.9] | 1.9 |  |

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
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 169.5, 699.4, 197.7] | [33.1, 169.9, 601.5, 198.1] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 172.6, 808.0, 216.8] | [761.9, 171.4, 809.9, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 172.6, 755.8, 216.8] | [709.7, 171.4, 757.7, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 274.3, 699.4, 302.5] | [33.1, 274.7, 601.5, 302.9] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 277.3, 808.0, 321.5] | [761.9, 276.2, 809.9, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 277.3, 755.8, 321.5] | [709.7, 276.2, 757.7, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 379.0, 699.4, 407.2] | [33.1, 379.4, 601.5, 407.6] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [711.6, 382.1, 755.8, 426.3] | [709.7, 381.0, 757.7, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [763.8, 382.1, 808.0, 426.3] | [761.9, 381.0, 809.9, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 483.8, 699.4, 512.0] | [33.1, 484.2, 601.5, 512.4] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [711.6, 486.9, 755.8, 531.0] | [709.7, 485.7, 757.7, 533.7] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [763.8, 486.9, 808.0, 531.0] | [761.9, 485.7, 809.9, 533.7] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 588.6, 699.4, 616.8] | [33.1, 589.0, 601.5, 617.1] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-edit | [763.8, 591.6, 808.0, 635.8] | [761.9, 590.5, 809.9, 638.5] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-call | [711.6, 591.6, 755.8, 635.8] | [709.7, 590.5, 757.7, 638.5] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | [33.1, 693.3, 699.4, 701.0] | [33.1, 693.7, 601.5, 701.0] | 97.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-5-call | [711.6, 696.4, 755.8, 701.0] | [709.7, 695.2, 757.7, 701.0] | 1.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-edit | [763.8, 696.4, 808.0, 701.0] | [761.9, 695.2, 809.9, 701.0] | 1.9 | touch target: 48 dp around the 44 dp circle |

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

## light / contacts-list@special

![light contacts-list@special](light-contacts-list@special.webp)

Pixels changed: **6.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 169.5, 699.4, 197.7] | [33.1, 169.9, 109.3, 198.1] | 590.1 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 173.3, 808.0, 217.5] | [761.9, 171.4, 809.9, 219.4] | 1.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 173.3, 755.8, 217.5] | [709.7, 171.4, 757.7, 219.4] | 1.9 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 275.8, 699.4, 307.0] | [33.1, 275.0, 126.9, 305.5] | 572.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 282.7, 808.0, 326.9] | [761.9, 279.6, 809.9, 327.6] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 282.7, 755.8, 326.9] | [709.7, 279.6, 757.7, 327.6] | 3.1 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 388.2, 699.4, 416.4] | [33.1, 385.9, 148.2, 414.1] | 551.2 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [763.8, 391.2, 808.0, 435.4] | [761.9, 387.4, 809.9, 435.4] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [711.6, 391.2, 755.8, 435.4] | [709.7, 387.4, 757.7, 435.4] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.1, 493.0, 699.4, 521.1] | [33.1, 490.7, 302.5, 518.9] | 396.9 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-call | [711.6, 496.0, 755.8, 540.2] | [709.7, 492.2, 757.7, 540.2] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-edit | [763.8, 496.0, 808.0, 540.2] | [761.9, 492.2, 809.9, 540.2] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.1, 597.7, 699.4, 625.9] | [33.1, 595.4, 158.9, 623.6] | 540.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-edit | [763.8, 600.8, 808.0, 645.0] | [761.9, 597.0, 809.9, 645.0] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-call | [711.6, 600.8, 755.8, 645.0] | [709.7, 597.0, 757.7, 645.0] | 3.8 | touch target: 48 dp around the 44 dp circle |
| contacts-item-5-name | missing | [33.1, 700.2, 274.7, 701.0] | | |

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
- only twinui: '   leading and trailing spaces   '

## light / contacts-list@typical

![light contacts-list@typical](light-contacts-list@typical.webp)

Pixels changed: **3.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [379.8, 40.4, 461.3, 67.8] | [381.0, 40.4, 460.2, 68.6] | 1.2 |  |
| contacts-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.1, 169.5, 699.4, 197.7] | [33.1, 169.9, 125.0, 198.1] | 574.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [763.8, 172.6, 808.0, 216.8] | [761.9, 171.4, 809.9, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [711.6, 172.6, 755.8, 216.8] | [709.7, 171.4, 757.7, 219.4] | 2.6 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.1, 274.3, 699.4, 302.5] | [33.1, 274.7, 113.1, 302.9] | 586.3 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [763.8, 277.3, 808.0, 321.5] | [761.9, 276.2, 809.9, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [711.6, 277.3, 755.8, 321.5] | [709.7, 276.2, 757.7, 324.2] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.1, 379.0, 699.4, 407.2] | [33.1, 379.4, 101.0, 407.6] | 598.4 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-edit | [763.8, 382.1, 808.0, 426.3] | [761.9, 381.0, 809.9, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-call | [711.6, 382.1, 755.8, 426.3] | [709.7, 381.0, 757.7, 429.0] | 2.7 | touch target: 48 dp around the 44 dp circle |
| contacts-add | [16.0, 474.7, 416.4, 530.7] | [16.0, 476.2, 416.4, 532.2] | 1.5 |  |
| contacts-import | [424.4, 474.7, 825.1, 533.0] | [424.4, 475.0, 825.1, 533.3] | 0.3 |  |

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

Pixels changed: **2.8%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 428.6] | [16.0, 369.5, 825.1, 430.5] | 1.9 |  |
| home-settings | [17.1, 445.7, 824.0, 501.7] | [16.0, 446.5, 825.1, 502.5] | 1.1 |  |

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

Pixels changed: **8.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 701.0] | [16.0, 369.5, 825.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## light / home@special

![light home@special](light-home@special.webp)

Pixels changed: **3.8%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 686.1] | [16.0, 369.5, 825.1, 688.0] | 1.9 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## light / home@typical

![light home@typical](light-home@typical.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [769.1, 48.0, 825.1, 104.0] | [769.1, 48.4, 825.1, 104.4] | 0.4 |  |
| home-start-emergency | [16.0, 128.0, 825.1, 204.2] | [16.0, 128.4, 825.1, 204.6] | 0.4 |  |
| home-contacts | [16.0, 220.2, 414.5, 352.4] | [16.0, 220.6, 414.5, 353.5] | 1.1 |  |
| home-places | [426.7, 220.2, 825.1, 352.4] | [426.7, 220.6, 825.1, 353.5] | 1.1 |  |
| home-readout | [16.0, 368.4, 825.1, 658.3] | [16.0, 369.5, 825.1, 660.2] | 1.9 |  |
| home-settings | [17.1, 675.4, 824.0, 701.0] | [16.0, 676.2, 825.1, 701.0] | 1.1 |  |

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

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@extreme

![light settings@extreme](light-settings@extreme.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@special

![light settings@special](light-settings@special.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@typical

![light settings@typical](light-settings@typical.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [382.9, 40.4, 458.3, 67.8] | [383.6, 40.4, 457.5, 68.6] | 0.8 |  |
| settings-back | [12.2, 43.0, 56.4, 65.1] | [10.3, 30.5, 58.3, 78.5] | 13.4 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-light | [297.9, 196.2, 542.9, 283.8] | [297.9, 197.0, 542.9, 285.0] | 1.2 |  |
| settings-theme-system | [41.1, 196.2, 285.7, 283.8] | [41.1, 197.0, 285.7, 285.0] | 1.2 |  |
| settings-theme-dark | [555.0, 196.2, 800.0, 283.8] | [555.0, 197.0, 800.0, 285.0] | 1.2 |  |
| settings-delete-account | [41.1, 445.3, 800.0, 497.5] | [41.1, 446.5, 800.0, 498.7] | 1.2 |  |
| settings-version | [41.1, 648.4, 800.0, 701.0] | [41.1, 649.5, 800.0, 701.0] | 1.1 |  |
| settings-version-value | [41.1, 676.6, 109.7, 700.6] | [41.1, 677.7, 110.1, 701.0] | 1.1 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

