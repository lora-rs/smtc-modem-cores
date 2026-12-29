//! SWL2001 LR20xx LoRa commands. GPIO reset and NSS wake are no-ops.
use core::{ffi, ptr, slice};
use embedded_hal::spi::{Operation, SpiDevice};
use lr20xx_hal_status_e::{
    self as Hal, LR20XX_HAL_STATUS_ERROR as ERROR, LR20XX_HAL_STATUS_OK as OK,
};
use smtc_modem_cores_sys::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum Status {
    Ok,
    Error,
}
impl From<lr20xx_status_t> for Status {
    fn from(value: lr20xx_status_t) -> Self {
        match value {
            lr20xx_status_e::LR20XX_STATUS_OK => Self::Ok,
            lr20xx_status_e::LR20XX_STATUS_ERROR => Self::Error,
        }
    }
}

#[repr(C)]
struct HalVtable {
    write: unsafe fn(*mut ffi::c_void, &[u8], &[u8]) -> Hal,
    read: unsafe fn(*mut ffi::c_void, &[u8], &mut [u8], bool) -> Hal,
}

/// Each call borrows the context exclusively for the duration of C's synchronous callbacks.
#[repr(C)]
pub struct Context<I> {
    // Must be first so the HAL can find the callbacks without knowing I.
    vtable: HalVtable,
    pub inner: I,
}
impl<I: SpiDevice> Context<I> {
    pub fn new(inner: I) -> Self {
        Self {
            inner,
            vtable: HalVtable {
                write: write::<I>,
                read: read::<I>,
            },
        }
    }
}
impl<I> Context<I> {
    fn ptr(&mut self) -> *const ffi::c_void {
        ptr::from_mut(self).cast()
    }

    pub fn get_irq_status(&mut self, irq: &mut u32) -> Status {
        unsafe { lr20xx_system_get_status(self.ptr(), ptr::null_mut(), ptr::null_mut(), irq) }
            .into()
    }

    pub fn calibrate_front_end(
        &mut self,
        points: &[lr20xx_radio_common_front_end_calibration_value_t],
    ) -> Status {
        // The helper serializes into a fixed three-element C array.
        if points.len() > 3 {
            return Status::Error;
        }
        unsafe {
            lr20xx_radio_common_calibrate_front_end_helper(
                self.ptr(),
                points.as_ptr(),
                points.len() as u8,
            )
        }
        .into()
    }

    pub fn read_register(&mut self, address: u32, value: &mut u32) -> Status {
        unsafe { lr20xx_regmem_read_regmem32(self.ptr(), address, value, 1) }.into()
    }

    pub fn write_register(&mut self, address: u32, value: u32) -> Status {
        unsafe { lr20xx_regmem_write_regmem32(self.ptr(), address, &value, 1) }.into()
    }

    pub fn reset(&mut self) -> Status {
        unsafe { lr20xx_system_reset(self.ptr()) }.into()
    }

    pub fn wakeup(&mut self) -> Status {
        unsafe { lr20xx_system_wakeup(self.ptr()) }.into()
    }

    pub fn get_errors(&mut self, errors: &mut lr20xx_system_errors_t) -> Status {
        unsafe { lr20xx_system_get_errors(self.ptr(), errors) }.into()
    }

    pub fn clear_errors(&mut self) -> Status {
        unsafe { lr20xx_system_clear_errors(self.ptr()) }.into()
    }

    pub fn set_dio_function(
        &mut self,
        dio: lr20xx_system_dio_t,
        func: lr20xx_system_dio_func_t,
        drive: lr20xx_system_dio_drive_t,
    ) -> Status {
        unsafe { lr20xx_system_set_dio_function(self.ptr(), dio, func, drive) }.into()
    }

    pub fn set_dio_rf_switch_cfg(
        &mut self,
        dio: lr20xx_system_dio_t,
        rf_switch_cfg: lr20xx_system_dio_rf_switch_cfg_t,
    ) -> Status {
        unsafe { lr20xx_system_set_dio_rf_switch_cfg(self.ptr(), dio, rf_switch_cfg) }.into()
    }

    pub fn set_dio_irq_cfg(
        &mut self,
        dio: lr20xx_system_dio_t,
        irq_cfg: lr20xx_system_irq_mask_t,
    ) -> Status {
        unsafe { lr20xx_system_set_dio_irq_cfg(self.ptr(), dio, irq_cfg) }.into()
    }

    pub fn clear_irq_status(&mut self, irqs_to_clear: lr20xx_system_irq_mask_t) -> Status {
        unsafe { lr20xx_system_clear_irq_status(self.ptr(), irqs_to_clear) }.into()
    }

    pub fn get_and_clear_irq_status(&mut self, irq: &mut lr20xx_system_irq_mask_t) -> Status {
        unsafe { lr20xx_system_get_and_clear_irq_status(self.ptr(), irq) }.into()
    }

    pub fn cfg_lfclk(&mut self, lfclock_cfg: lr20xx_system_lfclk_cfg_t) -> Status {
        unsafe { lr20xx_system_cfg_lfclk(self.ptr(), lfclock_cfg) }.into()
    }

    pub fn set_tcxo_mode(
        &mut self,
        supply_voltage: lr20xx_system_tcxo_supply_voltage_t,
        start_delay_in_32mhz_step: u32,
    ) -> Status {
        unsafe {
            lr20xx_system_set_tcxo_mode(self.ptr(), supply_voltage, start_delay_in_32mhz_step)
        }
        .into()
    }

    pub fn set_reg_mode(&mut self, reg_mode: lr20xx_system_reg_mode_t) -> Status {
        unsafe { lr20xx_system_set_reg_mode(self.ptr(), reg_mode) }.into()
    }

    pub fn calibrate(&mut self, blocks_to_calibrate: lr20xx_system_calibration_mask_t) -> Status {
        unsafe { lr20xx_system_calibrate(self.ptr(), blocks_to_calibrate) }.into()
    }

    pub fn set_sleep_mode(
        &mut self,
        sleep_cfg: &lr20xx_system_sleep_cfg_t,
        sleep_time: u32,
    ) -> Status {
        unsafe { lr20xx_system_set_sleep_mode(self.ptr(), sleep_cfg, sleep_time) }.into()
    }

    pub fn set_standby_mode(&mut self, standby_mode: lr20xx_system_standby_mode_t) -> Status {
        unsafe { lr20xx_system_set_standby_mode(self.ptr(), standby_mode) }.into()
    }

    pub fn configure_xosc(&mut self, xta: u8, xtb: u8, wait_time_us: u8) -> Status {
        unsafe { lr20xx_system_configure_xosc(self.ptr(), xta, xtb, wait_time_us) }.into()
    }

    pub fn set_rf_freq(&mut self, freq_in_hz: u32) -> Status {
        unsafe { lr20xx_radio_common_set_rf_freq(self.ptr(), freq_in_hz) }.into()
    }

    pub fn set_rx_path(
        &mut self,
        rx_path: lr20xx_radio_common_rx_path_t,
        boost_mode: lr20xx_radio_common_rx_path_boost_mode_t,
    ) -> Status {
        unsafe { lr20xx_radio_common_set_rx_path(self.ptr(), rx_path, boost_mode) }.into()
    }

    pub fn set_pa_cfg(&mut self, pa_cfg: &lr20xx_radio_common_pa_cfg_t) -> Status {
        unsafe { lr20xx_radio_common_set_pa_cfg(self.ptr(), pa_cfg) }.into()
    }

    pub fn set_tx_params(
        &mut self,
        power_half_dbm: i8,
        ramp_time: lr20xx_radio_common_ramp_time_t,
    ) -> Status {
        unsafe { lr20xx_radio_common_set_tx_params(self.ptr(), power_half_dbm, ramp_time) }.into()
    }

    pub fn set_rx_tx_fallback_mode(
        &mut self,
        fallback_mode: lr20xx_radio_common_fallback_modes_t,
    ) -> Status {
        unsafe { lr20xx_radio_common_set_rx_tx_fallback_mode(self.ptr(), fallback_mode) }.into()
    }

    pub fn set_pkt_type(&mut self, pkt_type: lr20xx_radio_common_pkt_type_t) -> Status {
        unsafe { lr20xx_radio_common_set_pkt_type(self.ptr(), pkt_type) }.into()
    }

    pub fn set_rx_timeout_stop_event(&mut self, is_stopped_on_preamble_detection: bool) -> Status {
        unsafe {
            lr20xx_radio_common_set_rx_timeout_stop_event(
                self.ptr(),
                is_stopped_on_preamble_detection,
            )
        }
        .into()
    }

    pub fn get_rssi_inst(&mut self, rssi_in_dbm: &mut i16, half_dbm_count: &mut u8) -> Status {
        unsafe { lr20xx_radio_common_get_rssi_inst(self.ptr(), rssi_in_dbm, half_dbm_count) }.into()
    }

    pub fn set_rx(&mut self, timeout_in_ms: u32) -> Status {
        unsafe { lr20xx_radio_common_set_rx(self.ptr(), timeout_in_ms) }.into()
    }

    pub fn set_rx_with_timeout_in_rtc_step(&mut self, timeout_in_rtc_step: u32) -> Status {
        unsafe {
            lr20xx_radio_common_set_rx_with_timeout_in_rtc_step(self.ptr(), timeout_in_rtc_step)
        }
        .into()
    }

    pub fn set_tx(&mut self, timeout_in_ms: u32) -> Status {
        unsafe { lr20xx_radio_common_set_tx(self.ptr(), timeout_in_ms) }.into()
    }

    pub fn set_tx_test_mode(&mut self, mode: lr20xx_radio_common_tx_test_mode_t) -> Status {
        unsafe { lr20xx_radio_common_set_tx_test_mode(self.ptr(), mode) }.into()
    }

    pub fn set_rx_duty_cycle_with_timing_in_rtc_step(
        &mut self,
        rx_period_in_rtc_step: u32,
        sleep_period_in_rtc_step: u32,
        mode: lr20xx_radio_common_rx_duty_cycle_mode_t,
    ) -> Status {
        unsafe {
            lr20xx_radio_common_set_rx_duty_cycle_with_timing_in_rtc_step(
                self.ptr(),
                rx_period_in_rtc_step,
                sleep_period_in_rtc_step,
                mode,
            )
        }
        .into()
    }

    pub fn get_rx_packet_length(&mut self, pkt_len: &mut u16) -> Status {
        unsafe { lr20xx_radio_common_get_rx_packet_length(self.ptr(), pkt_len) }.into()
    }

    pub fn lora_set_modulation_params(
        &mut self,
        mod_params: &lr20xx_radio_lora_mod_params_t,
    ) -> Status {
        unsafe { lr20xx_radio_lora_set_modulation_params(self.ptr(), mod_params) }.into()
    }

    pub fn lora_set_packet_params(
        &mut self,
        pkt_params: &lr20xx_radio_lora_pkt_params_t,
    ) -> Status {
        unsafe { lr20xx_radio_lora_set_packet_params(self.ptr(), pkt_params) }.into()
    }

    pub fn lora_configure_timeout_by_number_of_symbols(&mut self, n_symbols: u8) -> Status {
        unsafe { lr20xx_radio_lora_configure_timeout_by_number_of_symbols(self.ptr(), n_symbols) }
            .into()
    }

    pub fn lora_set_syncword(&mut self, syncword: u8) -> Status {
        unsafe { lr20xx_radio_lora_set_syncword(self.ptr(), syncword) }.into()
    }

    pub fn lora_configure_cad_params(
        &mut self,
        cad_params: &lr20xx_radio_lora_cad_params_t,
    ) -> Status {
        unsafe { lr20xx_radio_lora_configure_cad_params(self.ptr(), cad_params) }.into()
    }

    pub fn lora_set_cad(&mut self) -> Status {
        unsafe { lr20xx_radio_lora_set_cad(self.ptr()) }.into()
    }

    pub fn lora_get_packet_status(
        &mut self,
        pkt_status: &mut lr20xx_radio_lora_packet_status_t,
    ) -> Status {
        unsafe { lr20xx_radio_lora_get_packet_status(self.ptr(), pkt_status) }.into()
    }

    pub fn fifo_read_rx(&mut self, buffer: &mut [u8]) -> Status {
        let Ok(length) = u16::try_from(buffer.len()) else {
            return Status::Error;
        };
        unsafe { lr20xx_radio_fifo_read_rx(self.ptr(), buffer.as_mut_ptr(), length) }.into()
    }

    pub fn fifo_write_tx(&mut self, buffer: &[u8]) -> Status {
        let Ok(length) = u16::try_from(buffer.len()) else {
            return Status::Error;
        };
        unsafe { lr20xx_radio_fifo_write_tx(self.ptr(), buffer.as_ptr(), length) }.into()
    }

    pub fn fifo_clear_rx(&mut self) -> Status {
        unsafe { lr20xx_radio_fifo_clear_rx(self.ptr()) }.into()
    }

    pub fn fifo_clear_tx(&mut self) -> Status {
        unsafe { lr20xx_radio_fifo_clear_tx(self.ptr()) }.into()
    }

    pub fn write_regmem32_mask(&mut self, address: u32, mask: u32, data: u32) -> Status {
        unsafe { lr20xx_regmem_write_regmem32_mask(self.ptr(), address, mask, data) }.into()
    }

    pub fn lora_enable_sx1276_compatibility_mode(&mut self) -> Status {
        unsafe { lr20xx_workarounds_lora_enable_sx1276_compatibility_mode(self.ptr()) }.into()
    }

    pub fn lora_disable_sx1276_compatibility_mode(&mut self) -> Status {
        unsafe { lr20xx_workarounds_lora_disable_sx1276_compatibility_mode(self.ptr()) }.into()
    }
}

unsafe fn write<I: SpiDevice>(ctx: *mut ffi::c_void, cmd: &[u8], data: &[u8]) -> Hal {
    let spi = unsafe { &mut (*ctx.cast::<Context<I>>()).inner };
    let result = if data.is_empty() {
        spi.write(cmd)
    } else {
        spi.transaction(&mut [Operation::Write(cmd), Operation::Write(data)])
    };
    if result.is_ok() { OK } else { ERROR }
}

unsafe fn read<I: SpiDevice>(
    ctx: *mut ffi::c_void,
    cmd: &[u8],
    data: &mut [u8],
    direct: bool,
) -> Hal {
    let spi = unsafe { &mut (*ctx.cast::<Context<I>>()).inner };
    // The example HAL clocks two dummy bytes on the response transaction.
    // FIFO reads keep NSS asserted through the command and data.
    let prefix = if direct {
        cmd
    } else {
        if spi.write(cmd).is_err() {
            return ERROR;
        }
        if data.is_empty() {
            return OK;
        }
        &[0, 0]
    };
    let result = if prefix.is_empty() {
        spi.read(data)
    } else {
        spi.transaction(&mut [Operation::Write(prefix), Operation::Read(data)])
    };
    if result.is_ok() { OK } else { ERROR }
}

/// # Safety
/// Called by SWL2001 with a live exclusive Context and valid command and data buffers.
#[unsafe(no_mangle)]
unsafe extern "C" fn lr20xx_hal_write(
    ctx: *const ffi::c_void,
    cmd: *const u8,
    n: u16,
    data: *const u8,
    len: u16,
) -> Hal {
    unsafe {
        let write = (*ctx.cast::<HalVtable>()).write;
        let data = if len == 0 {
            &[]
        } else {
            slice::from_raw_parts(data, len.into())
        };
        write(ctx.cast_mut(), slice::from_raw_parts(cmd, n.into()), data)
    }
}

unsafe fn dispatch_read(
    ctx: *const ffi::c_void,
    cmd: *const u8,
    n: u16,
    data: *mut u8,
    len: u16,
    direct: bool,
) -> Hal {
    unsafe {
        let read = (*ctx.cast::<HalVtable>()).read;
        let cmd = if n == 0 {
            &[]
        } else {
            slice::from_raw_parts(cmd, n.into())
        };
        let data = if len == 0 {
            &mut []
        } else {
            // C output buffers may be uninitialized.
            data.write_bytes(0, len.into());
            slice::from_raw_parts_mut(data, len.into())
        };
        read(ctx.cast_mut(), cmd, data, direct)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lr20xx_hal_read(
    ctx: *const ffi::c_void,
    cmd: *const u8,
    n: u16,
    data: *mut u8,
    len: u16,
) -> Hal {
    unsafe { dispatch_read(ctx, cmd, n, data, len, false) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lr20xx_hal_direct_read_fifo(
    ctx: *const ffi::c_void,
    cmd: *const u8,
    n: u16,
    data: *mut u8,
    len: u16,
) -> Hal {
    unsafe { dispatch_read(ctx, cmd, n, data, len, true) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lr20xx_hal_direct_read(
    ctx: *const ffi::c_void,
    data: *mut u8,
    len: u16,
) -> Hal {
    unsafe { dispatch_read(ctx, ptr::null(), 0, data, len, true) }
}
#[unsafe(no_mangle)]
extern "C" fn lr20xx_hal_reset(_: *const ffi::c_void) -> Hal {
    OK
}
#[unsafe(no_mangle)]
extern "C" fn lr20xx_hal_wakeup(_: *const ffi::c_void) -> Hal {
    OK
}

/// Reference matching-network tables from SWL2001's example BSP.
/// Index zero corresponds to -10 dBm on LF and -17 dBm on HF.
pub fn pa_table(high_band: bool) -> &'static [lr20xx_pa_entry] {
    // Both arrays are immutable C globals with static storage duration.
    unsafe {
        if high_band {
            &lr20xx_pa_hf
        } else {
            &lr20xx_pa_lf
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal::spi::{ErrorKind, ErrorType};
    #[derive(Default)]
    struct Recorder(Vec<Vec<u8>>);
    impl ErrorType for Recorder {
        type Error = ErrorKind;
    }
    impl SpiDevice for Recorder {
        fn transaction(&mut self, ops: &mut [Operation<'_, u8>]) -> Result<(), ErrorKind> {
            let mut frame = vec![];
            for op in ops {
                match op {
                    Operation::Write(data) => frame.extend_from_slice(data),
                    Operation::Read(data) => {
                        data.fill(0x42);
                        frame.resize(frame.len() + data.len(), 0);
                    }
                    _ => unreachable!(),
                }
            }
            self.0.push(frame);
            Ok(())
        }
    }

    #[test]
    fn read_protocols() {
        let mut c = Context::new(Recorder::default());
        let mut errors = 0;
        assert_eq!(c.get_errors(&mut errors), Status::Ok);
        assert_eq!(errors, 0x4242);
        let mut irq = 0;
        assert_eq!(c.get_irq_status(&mut irq), Status::Ok);
        assert_eq!(irq, 0x42424242);
        let mut buf = [0; 3];
        assert_eq!(c.fifo_read_rx(&mut buf), Status::Ok);
        assert_eq!(buf, [0x42; 3]);
        assert_eq!(
            c.inner.0,
            [vec![1, 16], vec![0; 4], vec![0; 6], vec![0, 1, 0, 0, 0]]
        );
    }

    #[test]
    fn independent_contexts() {
        let mut a = Context::new(Recorder::default());
        let mut b = Context::new(Recorder::default());
        assert_eq!(a.fifo_write_tx(&[3, 4]), Status::Ok);
        assert_eq!(b.fifo_write_tx(&[5]), Status::Ok);
        assert_eq!(a.inner.0, [vec![0, 2, 3, 4]]);
        assert_eq!(b.inner.0, [vec![0, 2, 5]]);
    }

    #[test]
    fn calibration_bounds() {
        let mut c = Context::new(Recorder::default());
        let point = lr20xx_radio_common_front_end_calibration_value_t {
            frequency_in_hertz: 868_100_000,
            rx_path: 0,
        };
        // An empty list requests calibration at the current RF frequency.
        assert_eq!(c.calibrate_front_end(&[]), Status::Ok);
        assert_eq!(c.calibrate_front_end(&[point; 3]), Status::Ok);
        assert_eq!(c.calibrate_front_end(&[point; 4]), Status::Error);
        assert_eq!(
            c.inner.0,
            [vec![1, 0x23], vec![1, 0x23, 0, 218, 0, 218, 0, 218]]
        );
    }

    #[test]
    fn hal_errors_propagate() {
        struct Fail;
        impl ErrorType for Fail {
            type Error = ErrorKind;
        }
        impl SpiDevice for Fail {
            fn transaction(&mut self, _: &mut [Operation<'_, u8>]) -> Result<(), ErrorKind> {
                Err(ErrorKind::Other)
            }
        }
        let mut c = Context::new(Fail);
        assert_eq!(c.fifo_write_tx(&[1]), Status::Error);
        assert_eq!(c.fifo_read_rx(&mut [0; 1]), Status::Error);
        assert_eq!(c.get_irq_status(&mut 0), Status::Error);
        assert_eq!(c.get_errors(&mut 0), Status::Error);
    }
}
