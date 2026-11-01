# UI diff: hand-written vs twinui

hand-written: `/home/jqwop/github/twinui/target/ui-diff/before`  
twinui: `/home/jqwop/github/twinui/target/ui-diff/now`

| mode / state | pixels changed | worst bounds Δ (dp) | TalkBack differs |
|---|---|---|---|
| dark / home | 2.6% | 1.9 | yes |
| large-text / home | 10.9% | 26.7 | yes |
| light / home | 3.2% | 1.9 | yes |

## dark / home

![dark home](dark-home.png)

Pixels changed: **2.6%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ |
|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |
| home-readout | [16.0, 392.0, 395.4, 452.2] | [16.0, 393.1, 395.4, 454.1] | 1.9 |
| home-settings | [17.1, 469.3, 394.3, 525.3] | [16.0, 470.1, 395.4, 526.1] | 1.1 |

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

## large-text / home

![large-text home](large-text-home.png)

Pixels changed: **10.9%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ |
|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 74.7, 395.4, 130.7] | 3.1 |
| home-start-emergency | [16.0, 151.6, 395.4, 255.6] | [16.0, 157.3, 395.4, 269.7] | 14.1 |
| home-contacts | [16.0, 271.6, 199.6, 409.9] | [16.0, 285.7, 199.6, 430.9] | 21.0 |
| home-places | [211.8, 271.6, 395.4, 409.9] | [211.8, 285.7, 395.4, 430.9] | 21.0 |
| home-readout | [16.0, 425.9, 395.4, 489.5] | [16.0, 446.9, 395.4, 513.5] | 24.0 |
| home-settings | [17.1, 506.7, 394.3, 565.3] | [16.0, 529.5, 395.4, 592.0] | 26.7 |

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

## light / home

![light home](light-home.png)

Pixels changed: **3.2%**

| test ID | hand-written [l, t, r, b] | twinui | max Δ |
|---|---|---|---|
| home-profile | [339.4, 71.6, 395.4, 127.6] | [339.4, 72.0, 395.4, 128.0] | 0.4 |
| home-start-emergency | [16.0, 151.6, 395.4, 227.8] | [16.0, 152.0, 395.4, 228.2] | 0.4 |
| home-contacts | [16.0, 243.8, 199.6, 376.0] | [16.0, 244.2, 199.6, 377.1] | 1.1 |
| home-places | [211.8, 243.8, 395.4, 376.0] | [211.8, 244.2, 395.4, 377.1] | 1.1 |
| home-readout | [16.0, 392.0, 395.4, 452.2] | [16.0, 393.1, 395.4, 454.1] | 1.9 |
| home-settings | [17.1, 469.3, 394.3, 525.3] | [16.0, 470.1, 395.4, 526.1] | 1.1 |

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

