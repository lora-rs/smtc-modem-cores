#include <stdint.h>

// Layout of the example BSP tables in ral_lr20xx_bsp.c.
typedef struct {
    int8_t half_power;
    uint8_t pa_duty_cycle;
    uint8_t pa_lf_slices;
} lr20xx_pa_entry;

extern const lr20xx_pa_entry lr20xx_pa_lf[33];
extern const lr20xx_pa_entry lr20xx_pa_hf[30];
