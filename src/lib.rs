#![forbid(unsafe_code)]

//! Every technology's declaration, gathered for the surfaces (ADR-0064,
//! amendments 2026-10-22 and 2026-11-26).
//!
//! The owner, 2026-10-22: the runtime library the surfaces load carries
//! every technology's declaration — names, settings, kinds and words, never
//! the technologies' code — so every Location's settings are suggested and
//! checked on every surface. Each declaration is a `const` in its
//! technology's crate, beside its code, and the crate's `declaration`
//! feature builds it alone, its code and what that is built on behind the
//! default feature. This crate links each technology so and holds nothing
//! of its own but the list. A platform service depends on no technology
//! (`architecture.toml`), so the runtime cannot gather them:
//! xmip-core-operate, the library the surfaces load, links this crate and
//! carries what it gathers into the runtime's catalogue, which the language
//! server and the desktop ask (`xmip_technology_catalogue_v1`) and every
//! validation in the process reads.
//!
//! Gathered: every transport, 86 of them, open problem 48's step 3. The
//! vendor crates aws and azure come with the transports whose declarations
//! take a setting from them. The contracts declare theirs too and are not
//! listed: a surface is to find one by its library on the path, through
//! the C ABI, never by a list (ADR-0025, amendment 2026-12-06; open problem
//! 217).

use xcore::settings::Settings;

/// A transport technology's declaration: the settings a Location of it
/// takes beyond its address, and the schemes the address is entered with
/// to choose it — its `declaration::SETTINGS` and `SCHEMES`, the same
/// `const`s its `transport::Configured` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transport {
    /// Its settings, `technology` its module name.
    pub settings: &'static Settings,
    /// The schemes a Location's address chooses it by.
    pub schemes: &'static [&'static str],
}

/// The declaration of the transport technology `$crate_name`: its
/// `declaration` module's `SETTINGS` and `SCHEMES`, the one place every
/// technology writes them.
macro_rules! transport {
    ($crate_name:ident) => {
        Transport {
            settings: $crate_name::declaration::SETTINGS,
            schemes: $crate_name::declaration::SCHEMES,
        }
    };
}

/// Every transport technology's declaration, by module name.
pub const TRANSPORTS: &[Transport] = &[
    transport!(transport_activemq),
    transport!(transport_amqp),
    transport!(transport_as2),
    transport!(transport_as4),
    transport!(transport_aws_kinesis),
    transport!(transport_aws_s3),
    transport!(transport_aws_sns),
    transport!(transport_aws_sqs),
    transport!(transport_azure_blob),
    transport!(transport_azure_event_grid),
    transport!(transport_azure_event_hubs),
    transport!(transport_azure_service_bus),
    transport!(transport_bacnet),
    transport!(transport_bluetooth),
    transport!(transport_can_bus),
    transport!(transport_canopen),
    transport!(transport_coap),
    transport!(transport_cotp),
    transport!(transport_db2),
    transport!(transport_dds),
    transport!(transport_dhcp),
    transport!(transport_dicom),
    transport!(transport_dnp3),
    transport!(transport_dns),
    transport!(transport_ethercat),
    transport!(transport_ethernet),
    transport!(transport_ethernet_ip),
    transport!(transport_file),
    transport!(transport_ftp),
    transport!(transport_google_cloud_storage),
    transport!(transport_google_pub_sub),
    transport!(transport_hart),
    transport!(transport_http),
    transport!(transport_ibm_mq),
    transport!(transport_iec_60870_5_104),
    transport!(transport_iec_61850),
    transport!(transport_imap),
    transport!(transport_io_link),
    transport!(transport_iso_tp),
    transport!(transport_j1939),
    transport!(transport_kafka),
    transport!(transport_knx),
    transport!(transport_lorawan),
    transport!(transport_m_bus),
    transport!(transport_mariadb),
    transport!(transport_mdns),
    transport!(transport_mllp),
    transport!(transport_modbus),
    transport!(transport_mqtt),
    transport!(transport_msmq),
    transport!(transport_mssql),
    transport!(transport_mysql),
    transport!(transport_named_pipe),
    transport!(transport_nats),
    transport!(transport_nats_jetstream),
    transport!(transport_nfs),
    transport!(transport_obd_ii),
    transport!(transport_opc_ua),
    transport!(transport_oracle),
    transport!(transport_peppol),
    transport!(transport_pop3),
    transport!(transport_postgresql),
    transport!(transport_profinet),
    transport!(transport_rabbitmq),
    transport!(transport_redis_streams),
    transport!(transport_redpanda),
    transport!(transport_s7comm),
    transport!(transport_secs_gem),
    transport!(transport_serial),
    transport!(transport_sftp),
    transport!(transport_smb),
    transport!(transport_smtp),
    transport!(transport_snmp),
    transport!(transport_sqlite),
    transport!(transport_ssdp),
    transport!(transport_syslog),
    transport!(transport_tcp),
    transport!(transport_thread),
    transport!(transport_udp),
    transport!(transport_uds),
    transport!(transport_unix_socket),
    transport!(transport_webdav),
    transport!(transport_websocket),
    transport!(transport_wireless_hart),
    transport!(transport_wireless_m_bus),
    transport!(transport_zigbee),
];

#[cfg(test)]
mod tests {
    use super::*;
    use xcore::settings::Applies;

    #[test]
    fn every_declaration_gathered_is_sound_chosen_by_a_scheme_and_listed_once_in_order() {
        for declared in TRANSPORTS {
            let technology = declared.settings.technology;
            assert_eq!(
                declared.settings.problems(),
                Vec::<String>::new(),
                "{technology}"
            );
            assert!(!declared.schemes.is_empty(), "{technology} names no scheme");
        }
        assert!(
            TRANSPORTS
                .windows(2)
                .all(|pair| pair[0].settings.technology < pair[1].settings.technology),
            "by module name, each once"
        );
    }

    #[test]
    fn a_technologys_settings_are_gathered_with_what_its_vendor_crate_declares() {
        let applies = |technology: &str, setting: &str| {
            TRANSPORTS
                .iter()
                .find(|declared| declared.settings.technology == technology)
                .and_then(|declared| {
                    declared
                        .settings
                        .settings
                        .iter()
                        .find(|given| given.name == setting)
                })
                .map(|given| given.applies)
        };

        assert_eq!(
            applies("xmip-core-transport-aws-s3", "access_key_id"),
            Some(Applies::Both)
        );
        assert_eq!(
            applies("xmip-core-transport-azure-event-hubs", "key_name"),
            Some(Applies::Send)
        );
        assert_eq!(
            applies("xmip-core-transport-file", "name"),
            Some(Applies::Send)
        );
    }
}
