//! Nó Moral Money - Reconstrução Polkadot SDK 2025
//! Este ficheiro inicia o serviço real da blockchain, ligando o Runtime e as Paletes.

mod chain_spec;
mod service;

use clap::Parser;
use sc_cli::{SubstrateCli, ChainSpec};

// Estrutura de CLI do Substrate Moderno
#[derive(Parser, Debug)]
pub struct Cli {
	#[command(subcommand)]
	pub subcommand: Option<Subcommand>,

	#[clap(flatten)]
	pub run: sc_cli::RunCmd,
}

#[derive(Parser, Debug)]
pub enum Subcommand {
	/// Limpa a base de dados
	PurgeChain(sc_cli::PurgeChainCmd),
	/// Exporta o estado para JSON
	CheckBlock(sc_cli::CheckBlockCmd),
}

// Implementação obrigatória para o SDK reconhecer o teu nó
impl SubstrateCli for Cli {
	fn impl_name() -> String { "Moral Money Node".into() }
	fn impl_version() -> String { env!("CARGO_PKG_VERSION").into() }
	fn description() -> String { "Blockchain MMECO com Polkadot SDK 2025".into() }
	fn author() -> String { "Moral Money Team".into() }
	fn support_url() -> String { "https://github.com/nuno/mmeco/issues".into() }
	fn copyright_start_year() -> i32 { 2025 }
	fn load_spec(&self, id: &str) -> Result<Box<dyn ChainSpec>, String> {
		match id {
			"dev" | "" | "development" => Ok(Box::new(chain_spec::development_config()?)),
			path => Ok(Box::new(chain_spec::ChainSpec::from_json_file(std::path::PathBuf::from(path))?)),
		}
	}
}

fn main() -> sc_cli::Result<()> {
	let cli = Cli::parse();

	match &cli.subcommand {
		Some(Subcommand::PurgeChain(cmd)) => {
			let runner = cli.create_runner(cmd)?;
			runner.sync_run(|config| cmd.run(config.database))
		},
		Some(Subcommand::CheckBlock(cmd)) => {
			let runner = cli.create_runner(cmd)?;
			runner.async_run(|config| {
				let sc_service::PartialComponents { client, task_manager, import_queue, .. } =
					service::new_partial(&config)?;
				Ok((cmd.run(client, import_queue), task_manager))
			})
		},
		None => {
			let runner = cli.create_runner(&cli.run)?;
			println!("🚀 Moral Money Node a arrancar com Polkadot SDK...");
			runner.run_node_until_exit(|config| async move {
				match config.network.network_backend {
					sc_network::config::NetworkBackendType::Libp2p => service::new_full::<
						sc_network::NetworkWorker<
							mmeco_runtime::Block,
							<mmeco_runtime::Block as sp_runtime::traits::Block>::Hash,
						>,
					>(config)
					.map_err(sc_cli::Error::Service),
					sc_network::config::NetworkBackendType::Litep2p =>
						service::new_full::<sc_network::Litep2pNetworkBackend>(config)
							.map_err(sc_cli::Error::Service),
				}
			})
		},
	}
}
