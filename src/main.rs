use std::io::{self, Write};
use std::collections::HashMap;
use terminal_size::{terminal_size, Width};

#[derive(Clone)]
struct Misterio {
    nome: String,
    meditacao: String,
}

struct TercoApp {
    misterios: HashMap<String, Vec<Misterio>>,
    largura_terminal: usize,
}

impl TercoApp {
    // Constructor
    fn new() -> Self {
        let mut app = TercoApp {
            misterios: HashMap::new(),
            largura_terminal: if let Some((Width(w), _)) = terminal_size() {
                w as usize
            } else {
                80 // Default width
            },
        };
        app.inicializar_misterios();
        app
    }

    fn inicializar_misterios(&mut self) {
        // Mistérios Gozosos (Segunda e Sábado)
        let gozosos = vec![
            Misterio {
                nome: "1º Mistério Gozoso".to_string(),
                meditacao: "A Anunciação do Anjo a Nossa Senhora".to_string(),
            },
            Misterio {
                nome: "2º Mistério Gozoso".to_string(),
                meditacao: "A Visitação de Nossa Senhora a Santa Isabel".to_string(),
            },
            Misterio {
                nome: "3º Mistério Gozoso".to_string(),
                meditacao: "O Nascimento de Jesus em Belém".to_string(),
            },
            Misterio {
                nome: "4º Mistério Gozoso".to_string(),
                meditacao: "A Apresentação do Menino Jesus no Templo".to_string(),
            },
            Misterio {
                nome: "5º Mistério Gozoso".to_string(),
                meditacao: "A Perda e o Encontro do Menino Jesus no Templo".to_string(),
            },
        ];

        // Mistérios Dolorosos (Terça e Sexta)
        let dolorosos = vec![
            Misterio {
                nome: "1º Mistério Doloroso".to_string(),
                meditacao: "A Agonia de Jesus no Horto das Oliveiras".to_string(),
            },
            Misterio {
                nome: "2º Mistério Doloroso".to_string(),
                meditacao: "A Flagelação de Jesus".to_string(),
            },
            Misterio {
                nome: "3º Mistério Doloroso".to_string(),
                meditacao: "A Coroação de Espinhos".to_string(),
            },
            Misterio {
                nome: "4º Mistério Doloroso".to_string(),
                meditacao: "Jesus Carrega a Cruz até o Calvário".to_string(),
            },
            Misterio {
                nome: "5º Mistério Doloroso".to_string(),
                meditacao: "A Crucificação e Morte de Jesus".to_string(),
            },
        ];

        // Mistérios Gloriosos (Quarta e Domingo)
        let gloriosos = vec![
            Misterio {
                nome: "1º Mistério Glorioso".to_string(),
                meditacao: "A Ressurreição de Jesus".to_string(),
            },
            Misterio {
                nome: "2º Mistério Glorioso".to_string(),
                meditacao: "A Ascensão de Jesus ao Céu".to_string(),
            },
            Misterio {
                nome: "3º Mistério Glorioso".to_string(),
                meditacao: "A Vinda do Espírito Santo".to_string(),
            },
            Misterio {
                nome: "4º Mistério Glorioso".to_string(),
                meditacao: "A Assunção de Nossa Senhora".to_string(),
            },
            Misterio {
                nome: "5º Mistério Glorioso".to_string(),
                meditacao: "A Coroação de Nossa Senhora".to_string(),
            },
        ];

        // Mistérios Luminosos (Quinta)
        let luminosos = vec![
            Misterio {
                nome: "1º Mistério Luminoso".to_string(),
                meditacao: "O Batismo de Jesus no Rio Jordão".to_string(),
            },
            Misterio {
                nome: "2º Mistério Luminoso".to_string(),
                meditacao: "A Auto-revelação de Jesus nas Bodas de Caná".to_string(),
            },
            Misterio {
                nome: "3º Mistério Luminoso".to_string(),
                meditacao: "O Anúncio do Reino de Deus".to_string(),
            },
            Misterio {
                nome: "4º Mistério Luminoso".to_string(),
                meditacao: "A Transfiguração de Jesus".to_string(),
            },
            Misterio {
                nome: "5º Mistério Luminoso".to_string(),
                meditacao: "A Instituição da Eucaristia".to_string(),
            },
        ];

        self.misterios.insert("gozosos".to_string(), gozosos);
        self.misterios.insert("dolorosos".to_string(), dolorosos);
        self.misterios.insert("gloriosos".to_string(), gloriosos);
        self.misterios.insert("luminosos".to_string(), luminosos);
    }

    // Função principal que executa o terço
    fn rezar_terco(&self) {
        self.limpar_tela();
        println!("ROSARY CLI");
        println!();

        // Escolha dos mistérios
        let tipo_misterio = self.escolher_misterios();
        let misterios = self.misterios.get(&tipo_misterio).unwrap();

        // Início do terço
        self.mostrar_sinal_da_cruz();
        self.aguardar_tecla();

        // Creio
        self.limpar_tela();
        self.mostrar_terco_ascii(0, 0); // Highlight
        self.mostrar_oracao_sem_limpar("CREIO EM DEUS PAI",
                            "Creio em Deus Pai todo-poderoso, criador do céu e da terra; e em Jesus Cristo, seu único Filho, nosso Senhor; que foi concebido pelo poder do Espírito Santo; nasceu da Virgem Maria, padeceu sob Pôncio Pilatos, foi crucificado, morto e sepultado; desceu à mansão dos mortos; ressuscitou ao terceiro dia; subiu aos céus, está sentado à direita de Deus Pai todo-poderoso, donde há de vir a julgar os vivos e os mortos; creio no Espírito Santo, na santa Igreja Católica, na comunhão dos santos, na remissão dos pecados, na ressurreição da carne, na vida eterna. Amém.");
        self.aguardar_tecla();

        // Pai Nosso inicial
        self.limpar_tela();
        self.mostrar_terco_ascii(1, 0); // Highlight
        self.mostrar_oracao_sem_limpar("PAI NOSSO",
                            "Pai nosso que estais nos céus, santificado seja o vosso nome; venha a nós o vosso reino; seja feita a vossa vontade, assim na terra como no céu; o pão nosso de cada dia nos dai hoje; perdoai-nos as nossas ofensas, assim como nós perdoamos a quem nos tem ofendido; e não nos deixeis cair em tentação, mas livrai-nos do mal. Amém.");
        self.aguardar_tecla();

        // Três Ave Marias
        self.rezar_ave_marias(3, 2); // Beads 2, 3, 4

        // Glória ao Pai
        self.limpar_tela();
        self.mostrar_terco_ascii(5, 0); // Highlight
        self.mostrar_oracao_sem_limpar("GLÓRIA AO PAI",
                            "Glória ao Pai, e ao Filho, e ao Espírito Santo. Como era no princípio, agora e sempre, e por todos os séculos dos séculos. Amém.");
        self.aguardar_tecla();

        // Os cinco mistérios
        for (i, misterio) in misterios.iter().enumerate() {
            self.rezar_misterio(misterio, i + 1);
        }

        // Salve Rainha
        self.mostrar_oracao("SALVE RAINHA",
                            "Salve, Rainha, Mãe de misericórdia, vida, doçura e esperança nossa, salve! A vós bradamos, os degredados filhos de Eva; a vós suspiramos, gemendo e chorando neste vale de lágrimas. Eia, pois, advogada nossa, esses vossos olhos misericordiosos a nós volvei; e depois deste desterro mostrai-nos Jesus, bendito fruto do vosso ventre, ó clemente, ó piedosa, ó doce sempre Virgem Maria! Rogai por nós, santa Mãe de Deus, para que sejamos dignos das promessas de Cristo. Amém.");
        self.aguardar_tecla();

        self.limpar_tela();
        println!("TERÇO CONCLUÍDO COM SUCESSO!");
        println!("Que nossa mãe rainha interceda por nós!");
    }

    // Permite ao usuário escolher os mistérios
    fn escolher_misterios(&self) -> String {
        loop {
            println!("\nEscolha os mistérios para meditar:");
            println!("1 - Mistérios Gozosos (Segunda-feira e Sábado)");
            println!("2 - Mistérios Dolorosos (Terça-feira e Sexta-feira)");
            println!("3 - Mistérios Gloriosos (Quarta-feira e Domingo)");
            println!("4 - Mistérios Luminosos (Quinta-feira)");
            print!("\nDigite sua opção (1-4): ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();

            match input.trim() {
                "1" => return "gozosos".to_string(),
                "2" => return "dolorosos".to_string(),
                "3" => return "gloriosos".to_string(),
                "4" => return "luminosos".to_string(),
                _ => {
                    println!("Opção inválida! Tente novamente.");
                    continue;
                }
            }
        }
    }

    // Reza um mistério completo
    fn rezar_misterio(&self, misterio: &Misterio, numero: usize) {
        self.limpar_tela();
        println!("{}", "=".repeat(50));
        println!("{}º Mistério: {}", numero, misterio.nome);
        println!("Meditação: {}", misterio.meditacao);
        println!("{}", "=".repeat(50));
        self.aguardar_tecla();

        // Pai Nosso com mistério
        self.limpar_tela();
        self.mostrar_terco_ascii(0, numero); // Mostra o (O) do Pai Nosso
        println!("\nPAI NOSSO");
        println!("Pai nosso que estais nos céus, santificado seja o vosso nome; venha a nós o vosso reino; seja feita a vossa vontade, assim na terra como no céu; o pão nosso de cada dia nos dai hoje; perdoai-nos as nossas ofensas, assim como nós perdoamos a quem nos tem ofendido; e não nos deixeis cair em tentação, mas livrai-nos do mal. Amém.");
        println!("\n{}", "─".repeat(40));
        println!("{}º Mistério: {}", numero, misterio.nome);
        println!("Meditação: {}", misterio.meditacao);
        self.aguardar_tecla();

        // Dez Ave Marias com mistério
        self.rezar_ave_marias_com_misterio(10, misterio, numero);

        // Glória ao Pai com mistério
        self.limpar_tela();
        self.mostrar_terco_ascii(11, numero); // Highlight after last bead
        println!("\nGLÓRIA AO PAI");
        println!("Glória ao Pai, e ao Filho, e ao Espírito Santo. Como era no princípio, agora e sempre, e por todos os séculos dos séculos. Amém.");
        println!("\n{}", "─".repeat(40));
        println!("{}º Mistério: {}", numero, misterio.nome);
        println!("Meditação: {}", misterio.meditacao);
        self.aguardar_tecla();

        self.limpar_tela();
        println!("{}º Mistério concluído!", numero);
        self.aguardar_tecla();
    }

    // Reza Ave Marias com contador dinâmico e mistérios
    fn rezar_ave_marias_com_misterio(&self, quantidade: u32, misterio: &Misterio, decada: usize) {
        let ave_maria = "Ave Maria, cheia de graça, o Senhor é convosco; bendita sois vós entre as mulheres, e bendito é o fruto do vosso ventre, Jesus. Santa Maria, Mãe de Deus, rogai por nós, pecadores, agora e na hora da nossa morte. Amém.";

        for i in 1..=quantidade {
            self.limpar_tela();
            self.mostrar_terco_ascii(i, decada);
            println!("\nAVE MARIA ({}/{})", i, quantidade);
            println!("{}", ave_maria);
            println!("\n{}", "─".repeat(40));
            println!("Mistério: {}", misterio.nome);
            println!("Meditação: {}", misterio.meditacao);
            self.aguardar_tecla();
        }
    }

    // Reza Ave Marias sem mistério (para as 3 iniciais)
    fn rezar_ave_marias(&self, quantidade: u32, offset: u32) {
        let ave_maria = "Ave Maria, cheia de graça, o Senhor é convosco; bendita sois vós entre as mulheres, e bendito é o fruto do vosso ventre, Jesus. Santa Maria, Mãe de Deus, rogai por nós, pecadores, agora e na hora da nossa morte. Amém.";

        for i in 1..=quantidade {
            self.limpar_tela();
            self.mostrar_terco_ascii(i + offset - 1, 0);
            println!("\nAVE MARIA ({}/{})", i, quantidade);
            println!("{}", ave_maria);
            self.aguardar_tecla();
        }
    }

    fn mostrar_terco_ascii(&self, conta_atual: u32, decada_atual: usize) {
        // Beads for the initial prayers
        let mut initial_o = "(O)";
        let mut initial_ooo = ["o", "o", "o"];
        let mut cross = "+";

        // Beads for the decades
        let mut decade_os = ["(O)"; 5];
        let mut decades = vec![vec!["o"; 10]; 5];

        // Highlight the current bead
        if decada_atual == 0 {
            match conta_atual {
                0 => cross = "@",
                1 => initial_o = "@",
                2..=4 => initial_ooo[(conta_atual - 2) as usize] = "@",
                _ => {}
            }
        } else if decada_atual > 0 && decada_atual <= 5 {
            if conta_atual == 0 {
                decade_os[decada_atual - 1] = "@";
            } else if conta_atual > 0 && conta_atual <= 10 {
                decades[decada_atual - 1][(conta_atual - 1) as usize] = "@";
            }
        }

        let decade_strings: Vec<String> = decades.iter().enumerate().map(|(i, d)| {
            format!("{} {}", decade_os[i], d.join(" "))
        }).collect();
        
        let initial_ooo_string = initial_ooo.join(" ");

        println!("I.   {}", decade_strings[0]);
        println!("II.  {}", decade_strings[1]);
        println!("III. {}", decade_strings[2]);
        println!("IV.  {}", decade_strings[3]);
        println!("V.   {}", decade_strings[4]);
        println!("        |");
        println!("       {}", initial_o);
        println!("      {}", initial_ooo_string);
        println!("        |");
        println!("        {}", cross);
    }

    // Função para limpar a tela
    fn limpar_tela(&self) {
        print!("\x1B[2J\x1B[1;1H");
        io::stdout().flush().unwrap();
    }

    // Funções auxiliares para mostrar as orações
    fn mostrar_sinal_da_cruz(&self) {
        self.limpar_tela();
        println!("SINAL DA CRUZ");
        println!("Em nome do Pai, e do Filho, e do Espírito Santo. Amém.");
    }


    fn mostrar_oracao(&self, titulo: &str, oracao: &str) {
        self.limpar_tela();
        println!("{}", titulo);

        // Quebra a oração em linhas se necessário
        let linhas_oracao = quebrar_texto(oracao, self.largura_terminal.saturating_sub(2));
        for linha in linhas_oracao {
            println!("{}", linha);
        }
    }

    fn mostrar_oracao_sem_limpar(&self, titulo: &str, oracao: &str) {
        println!("\n{}", titulo);
        let linhas_oracao = quebrar_texto(oracao, self.largura_terminal.saturating_sub(2));
        for linha in linhas_oracao {
            println!("{}", linha);
        }
    }

    fn aguardar_tecla(&self) {
        print!("\n[Pressione Enter para continuar...]");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
    }
}

// Função para quebrar o texto em várias linhas(Tentativa de acessibilidade)
fn quebrar_texto(texto: &str, largura: usize) -> Vec<String> {
    let mut linhas = Vec::new();
    let mut linha_atual = String::new();

    for palavra in texto.split_whitespace() {
        if !linha_atual.is_empty() && linha_atual.len() + palavra.len() + 1 > largura {
            linhas.push(linha_atual.clone());
            linha_atual.clear();
        }

        if !linha_atual.is_empty() {
            linha_atual.push(' ');
        }
        linha_atual.push_str(palavra);
    }

    if !linha_atual.is_empty() {
        linhas.push(linha_atual);
    }

    linhas
}

// Função principal
fn main() {
    let app = TercoApp::new();
    app.rezar_terco();
}
