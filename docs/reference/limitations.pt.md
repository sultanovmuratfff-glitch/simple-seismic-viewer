# Limitações conhecidas

O Simple Seismic Viewer é focado em visualização e QC rápidos, confiáveis e somente leitura. Veja o que ele intencionalmente **não** faz hoje:

- **Visualizador somente leitura (sem edição/exportação de SEG-Y):** Seus arquivos sísmicos originais nunca são modificados em disco. Alterações em *Cabeçalhos / Estrutura* (`Aplicar alterações de cabeçalho`), AGC e filtros passa-banda aplicam-se apenas em memória para exibição e QC.
- **Sem rastreamento de horizontes, interpretação de falhas ou exibição de perfis de poço:** Para fluxos completos de interpretação estrutural e amarração sísmica-poço, utilize um pacote dedicado de interpretação após o QC rápido aqui.
- **Códigos de amostra SEG-Y legados `4`, `7` e `15`:** Ponto fixo com ganho (`4`) e formatos inteiros de 24 bits (`7`, `15`) não são suportados. Todos os formatos padrão Rev 1 e Rev 2 (`1`, `2`, `3`, `5`, `6`, `8`, `9`, `10`, `11`, `12`, `16`) são suportados em Big-endian e Little-endian.
- **Traços de comprimento variável e cabeçalhos textuais estendidos variáveis (`-1`):** Arquivos SEG-Y com comprimentos variáveis de traço (`fixed_length_flag = 0`) ou número não especificado de cabeçalhos textuais estendidos (`-1` terminado por `((SEG: EndText))`) ainda não são suportados.
- **Velocidade de seção de tempo em SEG-Y remoto:** Como o SEG-Y armazena traços sequencialmente, ler uma Seção de tempo horizontal via SSH ou S3 acessa todos os traços do cubo. Para fatiamento em tempo interativo e rápido pela rede, converta ou armazene os cubos em **Zarr** ou **MDIO**.
- **Exportação interativa em PNG:** Use a ferramenta de captura de tela do seu sistema operacional (ou a flag de CLI `--screenshot` para fluxos automatizados).
