# UI diff: hand-written vs twinui

hand-written: `/home/jqwop/github/twinui/target/ui-diff/before-twinui-small`  
twinui: `/home/jqwop/github/twinui/target/ui-diff/now-twinui-small`

| mode / state | pixels changed | worst bounds Δ (dp) | accepted IDs | TalkBack differs |
|---|---|---|---|---|
| dark / contacts-list@empty | 0.7% | 1.0 | 1 | yes |
| dark / contacts-list@extreme | 3.1% | 0.5 | 11 | yes |
| dark / contacts-list@special | 3.6% | 0.5 | 15 | yes |
| dark / contacts-list@typical | 2.4% | 1.0 | 10 | yes |
| dark / home@empty | 1.4% | 1.0 | 0 | yes |
| dark / home@extreme | 3.5% | 0.0 | 0 | yes |
| dark / home@special | 2.0% | 0.0 | 0 | yes |
| dark / home@typical | 2.4% | 0.0 | 0 | yes |
| dark / settings@empty | 4.6% | 1.0 | 1 | yes |
| dark / settings@extreme | 4.6% | 1.0 | 1 | yes |
| dark / settings@special | 4.6% | 1.0 | 1 | yes |
| dark / settings@typical | 4.6% | 1.0 | 1 | yes |
| large-text / contacts-list@empty | 8.3% | 23.0 | 1 | yes |
| large-text / contacts-list@extreme | 24.9% | inf | 13 | yes |
| large-text / contacts-list@special | 23.2% | 5.5 | 13 | yes |
| large-text / contacts-list@typical | 24.5% | 39.5 | 10 | yes |
| large-text / home@empty | 16.9% | 28.5 | 0 | yes |
| large-text / home@extreme | 19.9% | 23.5 | 0 | yes |
| large-text / home@special | 18.6% | 23.5 | 0 | yes |
| large-text / home@typical | 19.1% | 23.5 | 0 | yes |
| large-text / settings@empty | 17.7% | 38.5 | 1 | yes |
| large-text / settings@extreme | 17.7% | 38.5 | 1 | yes |
| large-text / settings@special | 17.7% | 38.5 | 1 | yes |
| large-text / settings@typical | 17.7% | 38.5 | 1 | yes |
| light / contacts-list@empty | 0.8% | 1.0 | 1 | yes |
| light / contacts-list@extreme | 3.2% | 0.5 | 11 | yes |
| light / contacts-list@special | 3.7% | 0.5 | 15 | yes |
| light / contacts-list@typical | 2.6% | 1.0 | 10 | yes |
| light / home@empty | 1.6% | 1.0 | 0 | yes |
| light / home@extreme | 3.4% | 0.0 | 0 | yes |
| light / home@special | 2.1% | 0.0 | 0 | yes |
| light / home@typical | 2.4% | 0.0 | 0 | yes |
| light / settings@empty | 5.3% | 1.0 | 1 | yes |
| light / settings@extreme | 5.3% | 1.0 | 1 | yes |
| light / settings@special | 5.3% | 1.0 | 1 | yes |
| light / settings@typical | 5.3% | 1.0 | 1 | yes |

## dark / contacts-list@empty

![dark contacts-list@empty](dark-contacts-list@empty.webp)

Pixels changed: **0.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-add | [48.0, 368.0, 176.0, 424.0] | [48.0, 369.0, 176.0, 425.0] | 1.0 |  |
| contacts-empty-import | [184.0, 368.0, 312.0, 426.0] | [184.0, 368.0, 312.0, 426.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## dark / contacts-list@extreme

![dark contacts-list@extreme](dark-contacts-list@extreme.webp)

Pixels changed: **3.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 183.0, 219.0, 211.0] | [33.0, 183.0, 219.0, 211.0] | 0.0 |  |
| contacts-item-0-edit | [283.0, 186.0, 327.0, 230.0] | [281.0, 184.0, 329.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 186.0, 275.0, 230.0] | [229.0, 184.0, 277.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 287.0, 219.0, 315.0] | [33.0, 287.0, 219.0, 315.0] | 0.0 |  |
| contacts-item-1-edit | [283.0, 290.0, 327.0, 334.0] | [281.0, 288.0, 329.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 290.0, 275.0, 334.0] | [229.0, 288.0, 277.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 391.0, 219.0, 419.0] | [33.0, 391.0, 219.0, 419.0] | 0.0 |  |
| contacts-item-2-call | [231.0, 394.0, 275.0, 438.0] | [229.0, 392.0, 277.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 394.0, 327.0, 438.0] | [281.0, 392.0, 329.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 495.0, 219.0, 523.0] | [33.0, 495.0, 219.0, 523.0] | 0.0 |  |
| contacts-item-3-edit | [283.0, 498.0, 327.0, 542.0] | [281.0, 496.0, 329.0, 544.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [231.0, 498.0, 275.0, 542.0] | [229.0, 496.0, 277.0, 544.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 599.0, 219.0, 627.0] | [33.0, 599.0, 219.0, 627.0] | 0.0 |  |
| contacts-item-4-call | [231.0, 602.0, 275.0, 640.0] | [229.0, 600.0, 277.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [283.0, 602.0, 327.0, 640.0] | [281.0, 600.0, 329.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |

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

## dark / contacts-list@special

![dark contacts-list@special](dark-contacts-list@special.webp)

Pixels changed: **3.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 183.0, 219.0, 211.0] | [33.0, 183.0, 109.5, 211.0] | 109.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [283.0, 186.5, 327.0, 230.5] | [281.0, 184.5, 329.0, 232.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 186.5, 275.0, 230.5] | [229.0, 184.5, 277.0, 232.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 287.5, 219.0, 318.5] | [33.0, 287.5, 127.5, 318.5] | 91.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [283.0, 294.0, 327.0, 338.0] | [281.0, 292.0, 329.0, 340.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 294.0, 275.0, 338.0] | [229.0, 292.0, 277.0, 340.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 398.5, 219.0, 426.5] | [33.0, 398.5, 148.0, 426.5] | 71.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [231.0, 401.5, 275.0, 445.5] | [229.0, 399.5, 277.0, 447.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 401.5, 327.0, 445.5] | [281.0, 399.5, 329.0, 447.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 502.5, 219.0, 530.5] | [33.0, 502.5, 219.0, 530.5] | 0.0 |  |
| contacts-item-3-edit | [283.0, 505.5, 327.0, 549.5] | [281.0, 503.5, 329.0, 551.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [231.0, 505.5, 275.0, 549.5] | [229.0, 503.5, 277.0, 551.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 606.5, 219.0, 634.5] | [33.0, 606.5, 159.0, 634.5] | 60.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [231.0, 609.5, 275.0, 640.0] | [229.0, 607.5, 277.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [283.0, 609.5, 327.0, 640.0] | [281.0, 607.5, 329.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |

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

## dark / contacts-list@typical

![dark contacts-list@typical](dark-contacts-list@typical.webp)

Pixels changed: **2.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 183.0, 219.0, 211.0] | [33.0, 183.0, 124.5, 211.0] | 94.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [283.0, 186.0, 327.0, 230.0] | [281.0, 184.0, 329.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 186.0, 275.0, 230.0] | [229.0, 184.0, 277.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 287.0, 219.0, 315.0] | [33.0, 287.0, 112.5, 315.0] | 106.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [283.0, 290.0, 327.0, 334.0] | [281.0, 288.0, 329.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 290.0, 275.0, 334.0] | [229.0, 288.0, 277.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 391.0, 219.0, 419.0] | [33.0, 391.0, 100.5, 419.0] | 118.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [231.0, 394.0, 275.0, 438.0] | [229.0, 392.0, 277.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 394.0, 327.0, 438.0] | [281.0, 392.0, 329.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-import | [184.0, 486.0, 344.0, 544.0] | [184.0, 486.0, 344.0, 544.0] | 0.0 |  |
| contacts-add | [16.0, 486.0, 176.0, 542.0] | [16.0, 487.0, 176.0, 543.0] | 1.0 |  |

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

Pixels changed: **1.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 442.0] | [16.0, 382.0, 344.0, 442.0] | 0.0 |  |
| home-settings | [17.0, 459.0, 343.0, 515.0] | [16.0, 458.0, 344.0, 514.0] | 1.0 |  |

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

Pixels changed: **3.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 640.0] | [16.0, 382.0, 344.0, 640.0] | 0.0 |  |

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

Pixels changed: **2.0%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 640.0] | [16.0, 382.0, 344.0, 640.0] | 0.0 |  |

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

Pixels changed: **2.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 640.0] | [16.0, 382.0, 344.0, 640.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## dark / settings@empty

![dark settings@empty](dark-settings@empty.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## dark / settings@extreme

![dark settings@extreme](dark-settings@extreme.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## dark / settings@special

![dark settings@special](dark-settings@special.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## dark / settings@typical

![dark settings@typical](dark-settings@typical.webp)

Pixels changed: **4.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## large-text / contacts-list@empty

![large-text contacts-list@empty](large-text-contacts-list@empty.webp)

Pixels changed: **8.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [131.5, 36.0, 228.5, 64.0] | [132.5, 36.0, 227.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-add | [48.0, 374.0, 176.0, 432.5] | [48.0, 393.0, 176.0, 455.5] | 23.0 |  |
| contacts-empty-import | [184.0, 374.0, 312.0, 434.5] | [184.0, 392.0, 312.0, 456.5] | 22.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## large-text / contacts-list@extreme

![large-text contacts-list@extreme](large-text-contacts-list@extreme.webp)

Pixels changed: **24.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [131.5, 36.0, 228.5, 64.0] | [132.5, 36.0, 227.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 193.5, 219.0, 222.5] | [33.0, 207.0, 219.0, 241.0] | 18.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [283.0, 199.0, 327.0, 243.0] | [281.0, 214.0, 329.0, 262.0] | 19.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 199.0, 275.0, 243.0] | [229.0, 214.0, 277.0, 262.0] | 19.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 302.5, 219.0, 331.5] | [33.0, 323.0, 219.0, 357.0] | 25.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [283.0, 308.0, 327.0, 352.0] | [281.0, 330.0, 329.0, 378.0] | 26.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 308.0, 275.0, 352.0] | [229.0, 330.0, 277.0, 378.0] | 26.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 411.5, 219.0, 440.5] | [33.0, 439.0, 219.0, 473.0] | 32.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [231.0, 417.0, 275.0, 461.0] | [229.0, 446.0, 277.0, 494.0] | 33.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 417.0, 327.0, 461.0] | [281.0, 446.0, 329.0, 494.0] | 33.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 520.5, 219.0, 549.5] | [33.0, 555.0, 219.0, 589.0] | 39.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-edit | [283.0, 526.0, 327.0, 570.0] | [281.0, 562.0, 329.0, 610.0] | 40.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [231.0, 526.0, 275.0, 570.0] | [229.0, 562.0, 277.0, 610.0] | 40.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 629.5, 219.0, 640.0] | missing | | |
| contacts-item-4-call | [231.0, 635.0, 275.0, 640.0] | missing | | |
| contacts-item-4-edit | [283.0, 635.0, 327.0, 640.0] | missing | | |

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
- only hand-written: 'Contact number 4 with a rather long family name Featherstonehaugh-4'
- only twinui: 'Back'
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

Pixels changed: **23.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [131.5, 36.0, 228.5, 64.0] | [132.5, 36.0, 227.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 193.5, 219.0, 225.5] | [33.0, 207.0, 124.5, 241.0] | 94.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [283.0, 202.5, 327.0, 246.5] | [281.0, 214.5, 329.0, 262.5] | 16.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 202.5, 275.0, 246.5] | [229.0, 214.5, 277.0, 262.5] | 16.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 309.5, 219.0, 347.5] | [33.0, 323.5, 145.5, 360.5] | 73.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [283.0, 323.5, 327.0, 367.5] | [281.0, 334.5, 329.0, 382.5] | 15.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 323.5, 275.0, 367.5] | [229.0, 334.5, 277.0, 382.5] | 15.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 435.5, 219.0, 464.5] | [33.0, 447.5, 171.0, 481.5] | 48.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [231.0, 441.0, 275.0, 485.0] | [229.0, 454.5, 277.0, 502.5] | 17.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 441.0, 327.0, 485.0] | [281.0, 454.5, 329.0, 502.5] | 17.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 544.5, 219.0, 573.5] | [33.0, 563.5, 219.0, 597.5] | 24.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-3-edit | [283.0, 550.0, 327.0, 594.0] | [281.0, 570.5, 329.0, 618.5] | 24.5 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [231.0, 550.0, 275.0, 594.0] | [229.0, 570.5, 277.0, 618.5] | 24.5 | touch target: 48 dp around the 44 dp circle |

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
- only twinui: 'Back'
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

Pixels changed: **24.5%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [131.5, 36.0, 228.5, 64.0] | [132.5, 36.0, 227.5, 69.5] | 5.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 193.5, 219.0, 222.5] | [33.0, 207.0, 142.5, 241.0] | 76.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [283.0, 199.0, 327.0, 243.0] | [281.0, 214.0, 329.0, 262.0] | 19.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 199.0, 275.0, 243.0] | [229.0, 214.0, 277.0, 262.0] | 19.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 302.5, 219.0, 331.5] | [33.0, 323.0, 128.5, 357.0] | 90.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [283.0, 308.0, 327.0, 352.0] | [281.0, 330.0, 329.0, 378.0] | 26.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 308.0, 275.0, 352.0] | [229.0, 330.0, 277.0, 378.0] | 26.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 411.5, 219.0, 440.5] | [33.0, 439.0, 114.0, 473.0] | 105.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [231.0, 417.0, 275.0, 461.0] | [229.0, 446.0, 277.0, 494.0] | 33.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 417.0, 327.0, 461.0] | [281.0, 446.0, 329.0, 494.0] | 33.0 | touch target: 48 dp around the 44 dp circle |
| contacts-import | [184.0, 511.5, 344.0, 572.0] | [184.0, 546.0, 344.0, 610.5] | 38.5 |  |
| contacts-add | [16.0, 511.5, 176.0, 570.0] | [16.0, 547.0, 176.0, 609.5] | 39.5 |  |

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

Pixels changed: **16.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 47.0, 344.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 255.0] | [16.0, 129.5, 344.0, 272.5] | 17.5 |  |
| home-contacts | [16.0, 271.0, 174.0, 409.5] | [16.0, 288.5, 174.0, 433.0] | 23.5 |  |
| home-places | [186.0, 271.0, 344.0, 409.5] | [186.0, 288.5, 344.0, 433.0] | 23.5 |  |
| home-readout | [16.0, 425.5, 344.0, 489.5] | [16.0, 449.0, 344.0, 515.0] | 25.5 |  |
| home-settings | [17.0, 506.5, 343.0, 565.0] | [16.0, 531.0, 344.0, 593.5] | 28.5 |  |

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

Pixels changed: **19.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 47.0, 344.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 255.0] | [16.0, 129.5, 344.0, 272.5] | 17.5 |  |
| home-contacts | [16.0, 271.0, 174.0, 409.5] | [16.0, 288.5, 174.0, 433.0] | 23.5 |  |
| home-places | [186.0, 271.0, 344.0, 409.5] | [186.0, 288.5, 344.0, 433.0] | 23.5 |  |
| home-readout | [16.0, 425.5, 344.0, 640.0] | [16.0, 449.0, 344.0, 640.0] | 23.5 |  |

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

Pixels changed: **18.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 47.0, 344.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 255.0] | [16.0, 129.5, 344.0, 272.5] | 17.5 |  |
| home-contacts | [16.0, 271.0, 174.0, 409.5] | [16.0, 288.5, 174.0, 433.0] | 23.5 |  |
| home-places | [186.0, 271.0, 344.0, 409.5] | [186.0, 288.5, 344.0, 433.0] | 23.5 |  |
| home-readout | [16.0, 425.5, 344.0, 640.0] | [16.0, 449.0, 344.0, 640.0] | 23.5 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: '<b>not bold</b> &amp; 50% off; DROP TABLE profile;--'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## large-text / home@typical

![large-text home@typical](large-text-home@typical.webp)

Pixels changed: **19.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 47.0, 344.0, 103.0] | 3.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 255.0] | [16.0, 129.5, 344.0, 272.5] | 17.5 |  |
| home-contacts | [16.0, 271.0, 174.0, 409.5] | [16.0, 288.5, 174.0, 433.0] | 23.5 |  |
| home-places | [186.0, 271.0, 344.0, 409.5] | [186.0, 288.5, 344.0, 433.0] | 23.5 |  |
| home-readout | [16.0, 425.5, 344.0, 640.0] | [16.0, 449.0, 344.0, 640.0] | 23.5 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only hand-written: 'Donepezil 10 mg at night; metformin 500 mg twice daily'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## large-text / settings@empty

![large-text settings@empty](large-text-settings@empty.webp)

Pixels changed: **17.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [135.5, 36.0, 225.0, 64.0] | [136.5, 36.0, 224.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 226.5, 126.0, 319.5] | [41.0, 239.0, 126.0, 339.0] | 19.5 |  |
| settings-theme-dark | [234.5, 226.5, 319.0, 319.5] | [234.5, 239.0, 319.0, 339.0] | 19.5 |  |
| settings-theme-light | [138.0, 226.5, 222.5, 319.5] | [138.0, 239.0, 222.5, 339.0] | 19.5 |  |
| settings-delete-account | [41.0, 570.5, 319.0, 625.0] | [41.0, 609.0, 319.0, 640.0] | 38.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## large-text / settings@extreme

![large-text settings@extreme](large-text-settings@extreme.webp)

Pixels changed: **17.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [135.5, 36.0, 225.0, 64.0] | [136.5, 36.0, 224.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 226.5, 126.0, 319.5] | [41.0, 239.0, 126.0, 339.0] | 19.5 |  |
| settings-theme-dark | [234.5, 226.5, 319.0, 319.5] | [234.5, 239.0, 319.0, 339.0] | 19.5 |  |
| settings-theme-light | [138.0, 226.5, 222.5, 319.5] | [138.0, 239.0, 222.5, 339.0] | 19.5 |  |
| settings-delete-account | [41.0, 570.5, 319.0, 625.0] | [41.0, 609.0, 319.0, 640.0] | 38.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## large-text / settings@special

![large-text settings@special](large-text-settings@special.webp)

Pixels changed: **17.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [135.5, 36.0, 225.0, 64.0] | [136.5, 36.0, 224.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 226.5, 126.0, 319.5] | [41.0, 239.0, 126.0, 339.0] | 19.5 |  |
| settings-theme-dark | [234.5, 226.5, 319.0, 319.5] | [234.5, 239.0, 319.0, 339.0] | 19.5 |  |
| settings-theme-light | [138.0, 226.5, 222.5, 319.5] | [138.0, 239.0, 222.5, 339.0] | 19.5 |  |
| settings-delete-account | [41.0, 570.5, 319.0, 625.0] | [41.0, 609.0, 319.0, 640.0] | 38.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## large-text / settings@typical

![large-text settings@typical](large-text-settings@typical.webp)

Pixels changed: **17.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [135.5, 36.0, 225.0, 64.0] | [136.5, 36.0, 224.0, 69.5] | 5.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 29.0, 58.0, 77.0] | 16.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 226.5, 126.0, 319.5] | [41.0, 239.0, 126.0, 339.0] | 19.5 |  |
| settings-theme-dark | [234.5, 226.5, 319.0, 319.5] | [234.5, 239.0, 319.0, 339.0] | 19.5 |  |
| settings-theme-light | [138.0, 226.5, 222.5, 319.5] | [138.0, 239.0, 222.5, 339.0] | 19.5 |  |
| settings-delete-account | [41.0, 570.5, 319.0, 625.0] | [41.0, 609.0, 319.0, 640.0] | 38.5 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / contacts-list@empty

![light contacts-list@empty](light-contacts-list@empty.webp)

Pixels changed: **0.8%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-empty-add | [48.0, 368.0, 176.0, 424.0] | [48.0, 369.0, 176.0, 425.0] | 1.0 |  |
| contacts-empty-import | [184.0, 368.0, 312.0, 426.0] | [184.0, 368.0, 312.0, 426.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue7fb'
- only hand-written: '\ue145'
- only hand-written: '\uf090'
- only twinui: 'Back'

## light / contacts-list@extreme

![light contacts-list@extreme](light-contacts-list@extreme.webp)

Pixels changed: **3.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 183.0, 219.0, 211.0] | [33.0, 183.0, 219.0, 211.0] | 0.0 |  |
| contacts-item-0-edit | [283.0, 186.0, 327.0, 230.0] | [281.0, 184.0, 329.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 186.0, 275.0, 230.0] | [229.0, 184.0, 277.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 287.0, 219.0, 315.0] | [33.0, 287.0, 219.0, 315.0] | 0.0 |  |
| contacts-item-1-edit | [283.0, 290.0, 327.0, 334.0] | [281.0, 288.0, 329.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 290.0, 275.0, 334.0] | [229.0, 288.0, 277.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 391.0, 219.0, 419.0] | [33.0, 391.0, 219.0, 419.0] | 0.0 |  |
| contacts-item-2-call | [231.0, 394.0, 275.0, 438.0] | [229.0, 392.0, 277.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 394.0, 327.0, 438.0] | [281.0, 392.0, 329.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 495.0, 219.0, 523.0] | [33.0, 495.0, 219.0, 523.0] | 0.0 |  |
| contacts-item-3-edit | [283.0, 498.0, 327.0, 542.0] | [281.0, 496.0, 329.0, 544.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [231.0, 498.0, 275.0, 542.0] | [229.0, 496.0, 277.0, 544.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 599.0, 219.0, 627.0] | [33.0, 599.0, 219.0, 627.0] | 0.0 |  |
| contacts-item-4-call | [231.0, 602.0, 275.0, 640.0] | [229.0, 600.0, 277.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [283.0, 602.0, 327.0, 640.0] | [281.0, 600.0, 329.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |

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

## light / contacts-list@special

![light contacts-list@special](light-contacts-list@special.webp)

Pixels changed: **3.7%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 183.0, 219.0, 211.0] | [33.0, 183.0, 109.5, 211.0] | 109.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [283.0, 186.5, 327.0, 230.5] | [281.0, 184.5, 329.0, 232.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 186.5, 275.0, 230.5] | [229.0, 184.5, 277.0, 232.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 287.5, 219.0, 318.5] | [33.0, 287.5, 127.5, 318.5] | 91.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [283.0, 294.0, 327.0, 338.0] | [281.0, 292.0, 329.0, 340.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 294.0, 275.0, 338.0] | [229.0, 292.0, 277.0, 340.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 398.5, 219.0, 426.5] | [33.0, 398.5, 148.0, 426.5] | 71.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [231.0, 401.5, 275.0, 445.5] | [229.0, 399.5, 277.0, 447.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 401.5, 327.0, 445.5] | [281.0, 399.5, 329.0, 447.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-name | [33.0, 502.5, 219.0, 530.5] | [33.0, 502.5, 219.0, 530.5] | 0.0 |  |
| contacts-item-3-edit | [283.0, 505.5, 327.0, 549.5] | [281.0, 503.5, 329.0, 551.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-3-call | [231.0, 505.5, 275.0, 549.5] | [229.0, 503.5, 277.0, 551.5] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-name | [33.0, 606.5, 219.0, 634.5] | [33.0, 606.5, 159.0, 634.5] | 60.0 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-4-call | [231.0, 609.5, 275.0, 640.0] | [229.0, 607.5, 277.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-4-edit | [283.0, 609.5, 327.0, 640.0] | [281.0, 607.5, 329.0, 640.0] | 2.0 | touch target: 48 dp around the 44 dp circle |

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

## light / contacts-list@typical

![light contacts-list@typical](light-contacts-list@typical.webp)

Pixels changed: **2.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| contacts-title | [140.0, 36.0, 220.5, 64.0] | [140.0, 36.0, 220.0, 64.0] | 0.5 |  |
| contacts-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| contacts-item-0-name | [33.0, 183.0, 219.0, 211.0] | [33.0, 183.0, 124.5, 211.0] | 94.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-0-edit | [283.0, 186.0, 327.0, 230.0] | [281.0, 184.0, 329.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-0-call | [231.0, 186.0, 275.0, 230.0] | [229.0, 184.0, 277.0, 232.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-name | [33.0, 287.0, 219.0, 315.0] | [33.0, 287.0, 112.5, 315.0] | 106.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-1-edit | [283.0, 290.0, 327.0, 334.0] | [281.0, 288.0, 329.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-1-call | [231.0, 290.0, 275.0, 334.0] | [229.0, 288.0, 277.0, 336.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-name | [33.0, 391.0, 219.0, 419.0] | [33.0, 391.0, 100.5, 419.0] | 118.5 | twinui's ID is the text's own width; nijii's fills the row |
| contacts-item-2-call | [231.0, 394.0, 275.0, 438.0] | [229.0, 392.0, 277.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-item-2-edit | [283.0, 394.0, 327.0, 438.0] | [281.0, 392.0, 329.0, 440.0] | 2.0 | touch target: 48 dp around the 44 dp circle |
| contacts-import | [184.0, 486.0, 344.0, 544.0] | [184.0, 486.0, 344.0, 544.0] | 0.0 |  |
| contacts-add | [16.0, 486.0, 176.0, 542.0] | [16.0, 487.0, 176.0, 543.0] | 1.0 |  |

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

Pixels changed: **1.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 442.0] | [16.0, 382.0, 344.0, 442.0] | 0.0 |  |
| home-settings | [17.0, 459.0, 343.0, 515.0] | [16.0, 458.0, 344.0, 514.0] | 1.0 |  |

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

Pixels changed: **3.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 640.0] | [16.0, 382.0, 344.0, 640.0] | 0.0 |  |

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

Pixels changed: **2.1%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 640.0] | [16.0, 382.0, 344.0, 640.0] | 0.0 |  |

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

Pixels changed: **2.4%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| home-profile | [288.0, 44.0, 344.0, 100.0] | [288.0, 44.0, 344.0, 100.0] | 0.0 |  |
| home-start-emergency | [16.0, 124.0, 344.0, 218.0] | [16.0, 124.0, 344.0, 218.0] | 0.0 |  |
| home-contacts | [16.0, 234.0, 174.0, 366.0] | [16.0, 234.0, 174.0, 366.0] | 0.0 |  |
| home-places | [186.0, 234.0, 344.0, 366.0] | [186.0, 234.0, 344.0, 366.0] | 0.0 |  |
| home-readout | [16.0, 382.0, 344.0, 640.0] | [16.0, 382.0, 344.0, 640.0] | 0.0 |  |

TalkBack:

- only hand-written: '\ue7fd'
- only hand-written: '\ue3c9'
- only hand-written: 'Start Emergency Search, 15-minute guided timer with checklist'
- only hand-written: '\ue5cc'
- only twinui: 'Profile'
- only twinui: 'Start Emergency Search'
- only twinui: '15-minute guided timer with checklist'

## light / settings@empty

![light settings@empty](light-settings@empty.webp)

Pixels changed: **5.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@extreme

![light settings@extreme](light-settings@extreme.webp)

Pixels changed: **5.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@special

![light settings@special](light-settings@special.webp)

Pixels changed: **5.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

## light / settings@typical

![light settings@typical](light-settings@typical.webp)

Pixels changed: **5.3%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ | accepted |
|---|---|---|---|---|
| settings-title | [143.0, 36.0, 217.5, 64.0] | [143.0, 36.0, 217.0, 64.0] | 0.5 |  |
| settings-back | [12.0, 39.0, 56.0, 61.0] | [10.0, 26.0, 58.0, 74.0] | 13.0 | touch target: twinui keeps Android's 48 dp minimum (nijii turns it off) |
| settings-theme-system | [41.0, 192.0, 126.0, 280.0] | [41.0, 192.0, 126.0, 281.0] | 1.0 |  |
| settings-theme-dark | [234.5, 192.0, 319.0, 280.0] | [234.5, 192.0, 319.0, 281.0] | 1.0 |  |
| settings-theme-light | [138.0, 192.0, 222.5, 280.0] | [138.0, 192.0, 222.5, 281.0] | 1.0 |  |
| settings-delete-account | [41.0, 489.0, 319.0, 541.0] | [41.0, 490.0, 319.0, 542.0] | 1.0 |  |

TalkBack:

- only hand-written: '\ue5cb'
- only hand-written: '\ue3ae'
- only hand-written: '\ue872'
- only hand-written: '\ue872'
- only twinui: 'Back'

