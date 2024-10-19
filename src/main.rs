mod types;

use types::*;

fn main() {
    println!("Occlum /dev/sgx IOCTL codes in hex:");

    println!("SGX_CMD_NUM_IS_EDMM_SUPPORTED            {:x}", SGX_CMD_NUM_IS_EDMM_SUPPORTED);
    println!("SGX_CMD_NUM_GET_EPID_GROUP_ID            {:x}", SGX_CMD_NUM_GET_EPID_GROUP_ID);
    println!("SGX_CMD_NUM_GEN_EPID_QUOTE               {:x}", SGX_CMD_NUM_GEN_EPID_QUOTE);
    println!("SGX_CMD_NUM_SELF_TARGET                  {:x}", SGX_CMD_NUM_SELF_TARGET);
    println!("SGX_CMD_NUM_VERIFY_REPORT                {:x}", SGX_CMD_NUM_VERIFY_REPORT);
    println!("SGX_CMD_NUM_CREATE_REPORT                {:x}", SGX_CMD_NUM_CREATE_REPORT);
    println!("SGX_CMD_NUM_DETECT_DCAP_DRIVER           {:x}", SGX_CMD_NUM_DETECT_DCAP_DRIVER);
    println!("SGX_CMD_NUM_GET_DCAP_QUOTE_SIZE          {:x}", SGX_CMD_NUM_GET_DCAP_QUOTE_SIZE);
    println!("SGX_CMD_NUM_GEN_DCAP_QUOTE               {:x}", SGX_CMD_NUM_GEN_DCAP_QUOTE);
    println!("SGX_CMD_NUM_GET_DCAP_SUPPLEMENTAL_SIZE   {:x}", SGX_CMD_NUM_GET_DCAP_SUPPLEMENTAL_SIZE);
    println!("SGX_CMD_NUM_VER_DCAP_QUOTE               {:x}", SGX_CMD_NUM_VER_DCAP_QUOTE);
    println!("SGX_CMD_NUM_KEY                          {:x}", SGX_CMD_NUM_KEY);

    //println!("{:x} SGX_CMD_NUM_IS_EDMM_SUPPORTED", SGX_CMD_NUM_IS_EDMM_SUPPORTED);
    //println!("{:x} SGX_CMD_NUM_GET_EPID_GROUP_ID", SGX_CMD_NUM_GET_EPID_GROUP_ID);
    //println!("{:x} SGX_CMD_NUM_GEN_EPID_QUOTE", SGX_CMD_NUM_GEN_EPID_QUOTE);
    //println!("{:x} SGX_CMD_NUM_SELF_TARGET", SGX_CMD_NUM_SELF_TARGET);
    //println!("{:x} SGX_CMD_NUM_VERIFY_REPORT", SGX_CMD_NUM_VERIFY_REPORT);
    //println!("{:x} SGX_CMD_NUM_CREATE_REPORT", SGX_CMD_NUM_CREATE_REPORT);
    //println!("{:x} SGX_CMD_NUM_DETECT_DCAP_DRIVER", SGX_CMD_NUM_DETECT_DCAP_DRIVER);
    //println!("{:x} SGX_CMD_NUM_GET_DCAP_QUOTE_SIZE", SGX_CMD_NUM_GET_DCAP_QUOTE_SIZE);
    //println!("{:x} SGX_CMD_NUM_GEN_DCAP_QUOTE", SGX_CMD_NUM_GEN_DCAP_QUOTE);
    //println!("{:x} SGX_CMD_NUM_GET_DCAP_SUPPLEMENTAL_SIZE", SGX_CMD_NUM_GET_DCAP_SUPPLEMENTAL_SIZE);
    //println!("{:x} SGX_CMD_NUM_VER_DCAP_QUOTE", SGX_CMD_NUM_VER_DCAP_QUOTE);
    //println!("{:x} SGX_CMD_NUM_KEY", SGX_CMD_NUM_KEY);
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct StructuredIoctlNum {
    cmd_id: u8,
    magic_char: u8,
    arg_size: u16,
    arg_type: StructuredIoctlArgType,
}

impl StructuredIoctlNum {
    pub const fn new<T>(
        cmd_id: u8,
        magic_char: u8,
        arg_type: StructuredIoctlArgType,
    ) -> StructuredIoctlNum {
        // TODO: make sure the size of T is not too big
        // assert!(std::mem::size_of::<T>() <= (std::u16::MAX as usize));
        let arg_size = std::mem::size_of::<T>() as u16;
        StructuredIoctlNum {
            cmd_id,
            magic_char,
            arg_size,
            arg_type,
        }
    }

    pub fn from_u32(raw_cmd_num: u32) -> StructuredIoctlNum {
        // bits: [0, 8)
        let cmd_id = (raw_cmd_num >> 0) as u8;
        // bits: [8, 16)
        let magic_char = (raw_cmd_num >> 8) as u8;
        // bits: [16, 30)
        let arg_size = ((raw_cmd_num >> 16) as u16) & 0x3FFF_u16;
        // bits: [30, 32)
        let arg_type = {
            let type_bits = ((raw_cmd_num) >> 30) as u8;
            StructuredIoctlArgType::from_u8(type_bits)
        };

        if arg_type == StructuredIoctlArgType::Void {
            if arg_size != 0 {
                panic!("invalid combination between type and size");
            }
        } else {
            if arg_size == 0 {
                panic!("invalid combination between type and size");
            }
        }

        StructuredIoctlNum {
            cmd_id,
            magic_char,
            arg_size,
            arg_type,
        }
    }

    pub const fn as_u32(&self) -> u32 {
        (self.cmd_id as u32)
            | (self.magic_char as u32) << 8
            | (self.arg_size as u32) << 16
            | (self.arg_type as u32) << 30
    }

    pub fn require_arg(&self) -> bool {
        self.arg_type != StructuredIoctlArgType::Void
    }

    pub fn cmd_id(&self) -> u8 {
        self.cmd_id
    }

    pub fn magic_char(&self) -> u8 {
        self.magic_char
    }

    pub fn arg_size(&self) -> usize {
        self.arg_size as usize
    }

    pub fn arg_type(&self) -> StructuredIoctlArgType {
        self.arg_type
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
#[repr(u8)]
pub enum StructuredIoctlArgType {
    Void = 0,
    Input = 1,
    Output = 2,
    InputOutput = 3,
}

impl StructuredIoctlArgType {
    pub fn from_u8(type_bits: u8) -> StructuredIoctlArgType {
        if type_bits > StructuredIoctlArgType::InputOutput as u8 {
            panic!("invalid bits for StructuredIoctlArgType");
        }
        unsafe { core::mem::transmute(type_bits) }
    }

    pub fn can_be_input(&self) -> bool {
        *self == StructuredIoctlArgType::Input || *self == StructuredIoctlArgType::InputOutput
    }

    pub fn can_be_output(&self) -> bool {
        *self == StructuredIoctlArgType::Output || *self == StructuredIoctlArgType::InputOutput
    }
}

/// Ioctl to check if EDMM (Enclave Dynamic Memory Management) is supported
pub const SGX_CMD_NUM_IS_EDMM_SUPPORTED: u32 =
    StructuredIoctlNum::new::<i32>(0, SGX_MAGIC_CHAR, StructuredIoctlArgType::Output).as_u32();

/// Ioctl to get the EPID group ID
pub const SGX_CMD_NUM_GET_EPID_GROUP_ID: u32 = StructuredIoctlNum::new::<sgx_epid_group_id_t>(
    1,
    SGX_MAGIC_CHAR,
    StructuredIoctlArgType::Output,
)
    .as_u32();

/// Ioctl to get EPID quote
pub const SGX_CMD_NUM_GEN_EPID_QUOTE: u32 = StructuredIoctlNum::new::<IoctlGenEPIDQuoteArg>(
    2,
    SGX_MAGIC_CHAR,
    StructuredIoctlArgType::InputOutput,
)
    .as_u32();

/// Ioctl to get the target info of the current enclave
pub const SGX_CMD_NUM_SELF_TARGET: u32 =
    StructuredIoctlNum::new::<sgx_target_info_t>(3, SGX_MAGIC_CHAR, StructuredIoctlArgType::Output)
        .as_u32();

/// Ioctl to create a report
pub const SGX_CMD_NUM_CREATE_REPORT: u32 = StructuredIoctlNum::new::<IoctlCreateReportArg>(
    4,
    SGX_MAGIC_CHAR,
    StructuredIoctlArgType::InputOutput,
)
    .as_u32();

/// Ioctl to verify a report
pub const SGX_CMD_NUM_VERIFY_REPORT: u32 =
    StructuredIoctlNum::new::<sgx_report_t>(5, SGX_MAGIC_CHAR, StructuredIoctlArgType::Input)
        .as_u32();

/// Ioctl to check if DCAP driver is installed on host
pub const SGX_CMD_NUM_DETECT_DCAP_DRIVER: u32 =
    StructuredIoctlNum::new::<i32>(6, SGX_MAGIC_CHAR, StructuredIoctlArgType::Output).as_u32();

/// Ioctl to get DCAP quote size
pub const SGX_CMD_NUM_GET_DCAP_QUOTE_SIZE: u32 =
    StructuredIoctlNum::new::<i32>(7, SGX_MAGIC_CHAR, StructuredIoctlArgType::Output).as_u32(); // 0x80047307

/// Ioctl to get DCAP quote
pub const SGX_CMD_NUM_GEN_DCAP_QUOTE: u32 = StructuredIoctlNum::new::<IoctlGenDCAPQuoteArg>(
    8,
    SGX_MAGIC_CHAR,
    StructuredIoctlArgType::InputOutput,
)
    .as_u32(); // 0xc0187308

/// Ioctl to get the verfication supplemental data size
pub const SGX_CMD_NUM_GET_DCAP_SUPPLEMENTAL_SIZE: u32 =
    StructuredIoctlNum::new::<i32>(9, SGX_MAGIC_CHAR, StructuredIoctlArgType::Output).as_u32(); // 0x80047309

/// Ioctl to verify DCAP quote
pub const SGX_CMD_NUM_VER_DCAP_QUOTE: u32 = StructuredIoctlNum::new::<IoctlVerDCAPQuoteArg>(
    10,
    SGX_MAGIC_CHAR,
    StructuredIoctlArgType::InputOutput,
)
    .as_u32(); // 0xc030730a

/// Ioctl to get the key of the current enclave
pub const SGX_CMD_NUM_KEY: u32 = StructuredIoctlNum::new::<IoctlGetKeyArg>(
    11,
    SGX_MAGIC_CHAR,
    StructuredIoctlArgType::InputOutput,
)
    .as_u32();

/// A magical number that distinguishes SGX ioctls for other ioctls
const SGX_MAGIC_CHAR: u8 = 's' as u8;
