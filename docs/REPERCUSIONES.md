# Repercusiones: cómo reacciona el mundo a cada cosa

Mapa de acoplamientos entre capas (causa → efecto). Una característica nueva no está terminada
hasta que se pregunta: *¿qué más toca esto?* Estado a la capa «secuelas» (versión 28).

## Cadenas ya conectadas

| Causa | Efectos que hoy produce |
|---|---|
| Sequía / clima | cosecha, precio, hambre, migración, descontento, **riesgo de incendio ×3** |
| Hambre | muertes, hurtos, descontento, migración, **contagio más fácil (infección)** |
| Crecida | grano ahogado, limo, **campos y casas** (daños), **resentimiento** |
| Incendio | grano quemado, muertos, **campos y casas**, **resentimiento**, pueblo a salvo 5 años |
| Volcán | grano sepultado, muertos, ceniza → suelo fértil 20 años, **casas y campos**, resentimiento |
| Epidemia | muertos, huérfanos y funerales, **brazos enfermos (cosecha)**, cuarentena (cuesta cosecha), **contagio por barco**, resentimiento |
| Casas destruidas | menos nacimientos, no caben recién llegados, menos almacén, **huida (migración)** hasta reconstruir |
| Resentimiento | **descontento** (50 % al mes), **legitimidad del gobernante**, **hurtos**, huida; se desvanece 40 %/mes |
| Defensa (diques, cortafuegos, evacuar, cuarentena) | menos daño y menos resentimiento, **crédito de legitimidad** |
| Pacto entre pueblos | **socorro de grano** al aliado golpeado, embargo/guerra cortan barcos |
| Barco que llega de un pueblo enfermo | puede **importar el brote** salvo cuarentena en el puerto |
| Reconstrucción | la hacienda paga jornales a los hogares: **dinero circula**, se detiene si no alcanza |
| Rasgo del pueblo (`traits`) | **cosecha**, probabilidad de **crecida**, reparto del **consejo** (ricos/devotos), **leyes iniciales**, tope del gravamen, **vivienda** |
| Hambre, guerra perdida, gravamen alto (`traits`) | **legitimidad** del gobernante; además **aprendizaje**: las crecidas suben las obras, el hambre el gravamen, la guerra la guardia, un escalón por propuesta anual |
| Dos crecidas en 20 años (`traits`) | el pueblo **levanta diques por su cuenta** con la hacienda del taller |
| Ley de era aprobada (`era_rules`) | según el paquete: **nivel de descontento** al que tiende el pueblo, **cosecha**, **guardia**, **hurtos**, **saneamiento (contagio)**, **estatutos del consejo** (gravamen, guardia…), un paso en la **hacienda** (de los hogares por riqueza o al jornal de obras), **legitimidad**, favor de los **grupos del consejo**, **ascensos cerrados o abiertos** |
| Propuesta de ley de era rechazada | cuesta **legitimidad** como cualquier estatuto fallido; el pueblo no la vuelve a ver en 6 años |
| Grupo del consejo agraviado (favor < 400, `era_rules`) | **presión de descontento** según su peso en el consejo |
| Suceso de facción (`era_rules`) | **descontento** de una vez, hacienda, o 12 meses de cosecha/guardia/hurtos/saneamiento; crónica con causa en el descontento del pueblo |
| Técnica ganada (`discoveries`) | **cosecha** (rotación, arado, molino), **incendios** y **reconstrucción** (herramientas, cantería), **hurtos** (pesos, escritura), **guardia** (ley escrita), **difusión del saber** (cartas), **aprendizaje** (escuelas), **rango 6** del gremio (escritura → fe, cantería → oficios, contabilidad → comercio); la **era** de la isla |
| Partida de 200 años (`campaign/length.rs`) | mercaderes, barcos, avisos de sequía y encargos siguen después del año 100; la **era de la automatización** pide medicina T5 en vez de T6, así que la isla ya no la salta |
| Técnica tardía ganada (`later_eras`) | **aprendizaje** (imprenta, electricidad, computación), **difusión** (imprenta, radio, redes), **reconstrucción** (vapor, automatización), **incendios** (electricidad), **hurtos** (banca, mercados), **cosecha** (abonos, biotecnología); las **eras 4 a 7** y las leyes de sus paquetes |
| Saber leer (`letters`) | **saber de las letras** (cada lector suma), **rangos 4+** de fe, comercio y medicina (puerta de lectura), **peso en el concejo** (cuenta doble), **bulos** (con gacetas) |
| Oficios de la tierra y cargos (`lore`) | su habilidad suma **saber** a su pueblo: agricultura, artesanía, comercio y letras → **técnicas**, **eras** y **lectores** antes; con más pescadores, **vedas** antes (`ecology`) |
| Veda, pueblo que crece o pobreza (`diet`) | mesa de **pan solo**: más **enfermedad**, más muertes de **niños**, algo menos de **nacimientos**; hijos más **bajos** y con algo menos de **salario** de por vida (la cosecha no cambia) |
| Rotación, abonos, electricidad y biotecnología (`diet`) | más **leche y carne** en las mesas de quien compra su pan |
| Año seco del ciclo (`climate`) | **sequía** mucho más probable en todos los pueblos a la vez; menos riadas |
| Año de lluvias tras la sequía (`climate`) | **más riadas** y más **tercianas** |
| Riada en el último año, o pueblo sin sitio (`diseases`) | **disentería** más probable; el saneamiento la frena |
| Tierras encharcadas (`diseases`) | **tercianas** cada mal verano |
| Montes clareados en invierno (`diseases` + `ecology`) | **pulmonía** más probable |
| Granero con más de un año de grano (`diseases`) | **peste** algo más probable |
| Escalón de medicina (`diseases`) | menos muertes de cada enfermedad; el último **vacuna** de la viruela |
| Pueblo que crece y pesca más de lo que el mar repone (`ecology`) | **menos pesca** (más hambre), **veda** hasta que el pescado vuelve |
| Leña, casas nuevas e incendios (`ecology`) | **menos monte**; con las laderas peladas, **más riadas** |
| Nuevo gobernante por herencia o designación (`largesse`) | **pósito abierto** un mes, **gravamen de la calle perdonado** tres meses (menos ingresos), **+100 de legitimidad** (menos guerras civiles) |
| Pósito (`posito`) | **reserva de grano** apartada en la abundancia (menos grano a la venta), **pan a precio justo** en la carestía (menos hambre, la moneda sigue a los jornales), **reparto gratis tras un motín** (corta los ciclos de motines) |
| Días de grano en el almacén (`price_signal`) | **precio** semanal (sin la capa subía cada otoño aunque el granero estuviera lleno) → quién puede **comprar pan** (hambre), **cargamentos** de los mercaderes hacia el pueblo caro, venta del **pósito** a precio justo, **descontento** |
| Aldeas (`hamlets`) | **más plazas de vivienda** (los nacimientos siguen cuando el pueblo estaba lleno: más gente, más demanda de grano, más lectores y saber), **más cosecha** (la tierra de la aldea), **monedas** de los hogares fundadores a la casa del pueblo | pueblo lleno 12 meses, tierra libre en su territorio, hogares que puedan pagar |
| Carta de pueblo (`charters`) | **un pueblo más** (gobierno, concejo, mercado, tesorería, guerras y pactos propios); el pueblo madre pierde **una cuarta parte de su gente**, grano y monedas, **plazas** y la **cosecha** de la aldea; el **territorio** se reparte | pueblo con sus 3 aldeas, lleno 12 meses, 300+ habitantes, aldea de 10 años, hueco libre (máx. 12) |
| Comarcas (`districts`) | **guerras** (ninguna dentro de la comarca; solo declara el pueblo madre), **incendios, epidemias y riadas** (probabilidad anual por la parte de vecinos de la comarca), **plaga** (la del pueblo madre, el mismo día), **leyes** del primer gobernante de un pueblo nuevo (las del pueblo madre) | pueblos con carta; sin dados propios |
| Moneda por cabeza (`indexation`) | **suelo y tope del pan**, **exenciones** del gravamen de riqueza y de herencias, líneas del **motín** (quién es pobre, qué se respeta), **coste de la casa** | cada mes: moneda en circulación por vecino vivo frente a la de los fundadores; sin dados |
| Acuñación (`mint`) | **tesorería** del pueblo (más limosnas y obras), **suelo y tope del precio del pan** en toda la isla (más moneda en circulación), **legitimidad** del gobernante (−20) | tesorería casi vacía y pueblo con hambre o descontento; moneda en la ceca; una vez al año |
| Obras de pago (`building`) | **monedas** del hogar que estrena casa a la casa del pueblo (y de ahí a los jornales); **espera** de la casa si no hay entrada | hogar nuevo sin casa, cuadrilla libre |
| Ganadería (`husbandry`) | **grano** al mercado cada mes (leche, huevos) y **carne** en los meses con muertos de hambre | rebaño del pueblo (escena) |
| Heridos (`wounds`) | **condición Wound** en supervivientes (menos trabajo, puede matar), **crónica** con causa en el desastre | incendio o erupción con muertes esperadas |
| Gravamen pagado (`treasury`) | **descontento** solo por lo que paga la calle (fuera del quinto más rico); el gravamen de los ricos financia limosnas sin enfadar al pueblo |
| Lectores y madres que leen (`learned_health`) | **saber médico** de la isla (niveles de medicina 4-6), **mortalidad infantil** y **muertes en el parto**; más gente que alimentar (**hambrunas**) |
| Incendio en un pueblo con archivo (`letters`) | pierde el **25 % del saber** de todos los campos; puede perder técnicas y retroceder de era |
| Agenda de quien gobierna (`politics`) | **arancel** del pueblo según su grupo → **cargamentos de grano** que llegan (los mercaderes cuentan el arancel) |
| Horno en casa (`goods`) | **leña** del monte (más monte pelado, más riadas), **monedas** de una casa a otra por materiales y jornales, más **consuelo** y un poco de **energía** en esa mesa (con `drive`, el consuelo solo alegra); familia y amigos lo usan prestado (**opinión** decide a quién) |
| Molino, horno o cervecería del pueblo (`goods`) | **brazos** que salen del campo unos días por semana (menos cosecha), **jornales** a quien trabaja allí, **monedas** paradas en la caja, **tesorería** (paga la obra y recoge lo que sobra o queda al cerrar); el molino de agua solo ayuda a la **cosecha** si el pueblo lo tiene en pie y con molinero |
| Carestía con cervecería (`goods`) | deja de hacerse cerveza y el **grano** de la cuba vuelve al mercado |
| Incendio con talleres (`goods`) | el taller **cierra** hasta repararse; las casas pierden sus hornos y molinos de mano |
| Prohibir la cerveza (`goods`) | con grano de sobra, **descontento** ese mes y menos **legitimidad**; en carestía nadie lo reprocha |
| Campo con dueño (`holdings`) | quien lo trabaja sin ser de la casa deja un cuarto del **jornal** a su dueño; la tierra buena da más **cosecha** y se **cansa** sin descanso; el dueño paga el cuidado; a los campos llegan antes los de casa, luego quien más saca de ellos |
| Casa con dueño (`holdings`) | **alquiler** cada mes; antes se guarda el pan de una semana; tres meses sin pagar y el dueño decide según su carácter: perdonar, esperar o echar → **opinión** de quien se va (y de sus amigos si es invierno), **techo** (en tres meses nadie les alquila otra: con familia, en una casa del pueblo o al raso, con peor **ánimo** y más **enfermedad**); la casa vacía se estropea hasta caer |
| Muerte de quien tiene algo (`holdings`) | un tercio a la pareja y el resto a los hijos; el **gravamen de herencias** cuenta la tierra, nunca toca el pan de un mes y, si en dos años no se paga, el **pueblo** se queda con algo |
| Tierra y casas como riqueza (`holdings`) | **gravamen** mensual (más **tesorería**), distancia entre ricos y pobres (**descontento**), quién es dueño en el **concejo** y quién llega a **gobernar** por riqueza |
| Mal año (`holdings`) | quien no tiene para pan **vende**, y barato si muchos venden a la vez; quien tiene moneda compra: así nacen las grandes haciendas |
| Trato o alquiler de quien se sigue (`deals`) | lo mismo que haría un vecino, preguntado: vender y comprar mueven **moneda** y **riqueza**; esperar, perdonar o echar mueven la **opinión** y el **techo** del inquilino; pedir tiempo cuesta la opinión del dueño y dura medio año; lo que se dice a un inquilino vale un año para todos |
| Deuda vieja de alquiler (`landlords`) | cada dueño la acaba según su **codicia** (que también enseña el crédito), su paciencia, lo que piensa del inquilino y lo que ha vivido: perdonarla, arreglarla o echar → **opinión**, **techo**; perder una deuda endurece al dueño, y a quien fue perdonado o echado lo ablanda cuando tenga casas |
| Acogidos que se mudan (`lodgers`) | cuando una familia que alquila pasa a una casa suya, la que tenía acogida **cuenta en la casa nueva**: ya no puede entrar una tercera, que busca otro techo o duerme al raso |
| Muertos o casas perdidas en una calamidad (`remembrance`) | si son bastantes, el pueblo **guarda ese día** cada año: compañía para quien acude, mejor **opinión** entre quienes perdieron a alguien por lo mismo; los niños lo oyen en casa y el **recuerdo** pasa a otra generación, más flojo; con `psyche`, ese día cada cual **siente** lo que fue para él |
| Mueren quienes vivieron una calamidad (`remembrance`) | el día se vuelve **fiesta**, con compañía para todo el pueblo; si casi nadie lo recuerda, se pierde |
| Quien lleva un taller (`bosses`) | su manera, que sale de su carácter y de lo que vivió trabajando, mueve **sueldos**, **precio** del pan, la harina y la cerveza, **quién trabaja** y la **opinión** de los suyos; quien es tratado mal se va o no vuelve, y lo recuerda si un día manda; cerrar o perder gente cambia a quien manda; lo que sobra es **moneda** de la familia (cuenta como **riqueza** para el gravamen) y un mal mes la gasta |
| Pueblo pequeño (`daily_bread`) | su negocio aparta menos antes de pagar: hay **jornales** donde antes no había ninguno → menos **muertes de hambre** junto a un granero lleno |
| Hambre seria en casa y ni una moneda (`daily_bread`) | quien está sano **trabaja** esa semana, salvo orden o año planeado: menos descanso y visitas en esa casa, más **jornal** |
| Casa sin más moneda que la del pan (`daily_bread`) | la **renta** del campo espera: menos moneda para el **dueño**, y menos moneda que **sale del pueblo** cuando el dueño es de otro |
| La pesca del día tiene dueño (`fish_trade`, en el juego desde 2026-12-31) | el pescado deja de ser gratis para quien no pesca: la casa de la barca come de lo suyo y vende el resto en la orilla, más barato que el pan, así que la **moneda** pasa de las casas que compran a las de los pescadores y, con puestos (`trade.weights` y un tendero de rango 2), a las de los tenderos (cuenta como **riqueza** para el gravamen y el **descontento**); quien no puede pagarlo come **pan**, **limosna** o el pescado de ayer que se regala, de modo que cambian la **demanda de grano**, el **hambre** de los pobres y la **dieta**; el caladero no cambia |
| Un pueblo trae pescado de otro por el camino (`fish_road`, apagada) | **monedas** del pueblo caro a las barcas del barato; en el barato quedan **menos raciones baratas** para sus puestos y sus casas (como mucho la mitad de lo ofrecido sale); en el caro hay **más pescado** al día siguiente; el tendero que viaja **no tiene puesto** ese día; lo que no se vende al día siguiente se **pierde**, y si quien lo trajo no tiene puesto ese día se **regala** en la orilla; un día sin barcas ese puesto vende **antes** de que se reparta la pesca común |
| Alguien con pan de sobra ve pasar hambre a los suyos (`customs`) | empieza **una mesa cada año**: monedas de las casas que lo aprecian al **mercado**, grano del **granero** a quien más hambre tiene, y mejor **opinión** de quien la pone |
| Muere o se muda quien pone una mesa (`customs`) | la toma la casa que más años ha pagado, o la costumbre **se acaba** |
| Motín (`holdings`) | los alquileres más duros del pueblo vuelven a la **costumbre**, y los de quien echó a alguien ese año |
| Alguien pasa hambre en casa (`necessity`) | los demás del hogar lo **sienten al elegir la semana**: más **trabajo** y menos descanso, visitas y estudio → más jornal en esa casa, menos **muertes de hambre**, menos **motines** |
| La bolsa de casa (`drive`) | vacía: más semanas de **trabajo y ahorro**; llena: más **gasto en el mercado**, que devuelve moneda a los demás → menos **desigualdad**, menos **protestas y motines**. La comodidad solo levanta el **ánimo**: una capa que dé comodidad casi no mueve ni trabajo ni dinero |
| Plaza libre en un oficio (`promotions`) | la da quien más rango tiene en ese oficio y pueblo: **mérito** (habilidad y estudio reciente) más lo que piensa del candidato (**opinión**, valores parecidos, **familia**, miedo a que le haga sombra), rebajado por su sentido de la justicia; pesan los **compañeros**. De ahí salen **rango**, **jornal**, **fama** y quién sostiene la medicina, la cosecha y la guardia; si alguien con más mérito queda fuera, la **crónica** lo cuenta |
| Un niño juega (`childhood`) | con otro de su edad: sube la **opinión** de ambos, y a veces acaba en **pelea** y baja → amistades y rivalidades en la **crónica**; de mayores se apagan casi todas, porque la opinión se olvida un punto por semana |
| Un niño aprende (`childhood`) | entre los 5 y los 12, cada semana sube la probabilidad de **leer** que ya dan la escuela y los padres; sin una ni otros no hay nada que subir |
| Un niño ayuda en casa desde los 8 (`childhood`) | la mitad de esas semanas las pasa en el **trabajo del padre o la madre** que más sabe de su oficio → **habilidad** de partida si a los 16 toma ese oficio, y con ella un **ascenso** más temprano |
| Visita o ayuda de la semana (`ties`) | va a quien mejor quiere a esa persona hasta ganárselo, y luego al siguiente → **amistades** que duran, porque el cariño se enfría a la mitad de ritmo que el rencor; pesan en **bodas**, **ascensos** y ayuda al que **no puede pagar el pan** |
| Duelo, enfermedad o hambre de alguien (`ties`) | sus amistades lo **consuelan**, o va él a buscarlas: sube la **opinión**, da **sentido**, y a veces unas **monedas** de casa a casa; quien lo deja «para otro día» pierde algo de su aprecio |
| Rival en la puerta (`ties`) | discutir baja la **opinión** de los dos, dejar hablar la sube y cansa, marcharse no cambia nada |
| Un hogar con hambre grave y sin para pan (`survival`) | cada uno desde los 5 años sale a por comida; la probabilidad suma **genes, don, práctica, carácter, edad, salud, amistades y estación** → menos **muertes por falta de dinero**, algo menos de **desigualdad** (la limosna sale de casas con pan de sobra y los recados, del negocio del pueblo), y cada día enseña y endurece |
| Bosque o mar agotados (`survival` + `ecology`) | recolectar y pescar dan menos justo cuando más falta hace |
| Quien se queda sin nadie que le mantenga (`refuge`) | padre o madre vivos, **familia**, **vecinos** o la casa del pueblo: quien acoge reparte su **bolsa** entre más bocas, y el acogido le guarda **aprecio** |
| Letra escrita y medicina de nivel 2 (`refuge` + `discoveries`) | el pueblo abre su **casa de acogida**; la paga el negocio, un impuesto a los más ricos o la limosna de los devotos, según **quién gobierna**; si ese saber se pierde, cierra |
| Ratos con la gente (`ties` + `choices`) | cada acto gasta una **semana del año** de la vida seguida: menos días para el trabajo, el estudio o el descanso |
| Padre o madre que enferma (`childhood_surprises`) | sus hijos de 5 a 15 lo cuidan o no: **la enfermedad dura menos** (y con ella el jornal perdido), mejor **opinión**, menos **energía** y convivencia del niño |
| Pelea entre niños (`childhood_surprises`) | a veces culpan al hermano: decir la verdad, callar o cargar con ella mueve **opiniones** entre hermanos y con los padres |
| Reto o burla (`childhood_surprises`) | **opinión** del otro niño, y a veces una **herida** (capa de enfermedades: puede matar) |
| Mudanza de una familia (`childhood_surprises`) | los niños que dejan amigos se despiden, prometen **cartas** (si alguien **lee** en las dos casas) o no salen → cuánto dura la **amistad** |
| Hogar con hambre que no puede pagar el pan y no recibe limosna (`credit`) | **préstamo** de una semana de pan del quinto más rico del pueblo (o de la tesorería, o de la ceca): monedas del rico al pobre y de ahí a la casa del pueblo; **retención del jornal** por encima del pan del día | jornales que respalden la deuda; sin dados |
| Préstamo vencido sin pagar (`credit`) | **embargo** por encima de unos días de pan y de parte del jornal, **opinión** del acreedor y **fama** del deudor, sin crédito un año, **descontento** del pueblo por hogares embargados; lo que no se cobra lo **pierde el acreedor** (riqueza del rico al pobre) |
| Motín (`credit`) | **arden las deudas** de los hogares pobres del pueblo |
| Muerte del último de un hogar (`credit`) | las **deudas se pagan antes que las herencias**; lo que le debían pasa a sus herederos o a la tesorería |
| Tarjas o pesas, ley escrita y contabilidad, banca (`credit` + `discoveries`) | **cómo se fía** en el pueblo: de palabra entre parientes (sin interés ni embargo) → deuda apuntada (interés, embargo) → contrato (jornal embargable, presta la tesorería, **casas a crédito**) → banca (el préstamo se reparte entre cinco, interés más bajo); si el pueblo pierde la técnica, vuelve atrás |
| Hogar sin la entrada de su casa (`credit` + `building`) | donde las deudas se firman, **toma fiada la entrada**: la casa se levanta antes, monedas del rico a la casa del pueblo |
| Mercader al que no le alcanza para la carga (`credit` + `trade`) | desde las tarjas **toma fiada** parte de la carga (hasta otro tanto de lo suyo) y la paga de la **venta** en destino: más grano embarcado; si vende mal, deuda |
| Gremio de comercio (`credit` + `careers`) | desde las tarjas sus hogares son los **prestamistas** del pueblo: se les pide antes que a nadie, cobran el interés y cargan con los impagos |
| Banca en el pueblo (`credit` + `discoveries`) | **banco**: los que pueden prestar **depositan**, el banco presta por encima de su reserva y abona interés; hay **más dinero que moneda**; el ahorrador sin pan **retira** antes de endeudarse |
| Retiro que el banco no puede pagar, o pérdidas de un quinto de los depósitos (`credit`) | **corrida**: los ahorradores se reparten la caja y pierden el resto, los préstamos pasan a la **tesorería**, sube el **descontento**, el banco cierra tres años |
| Carácter de quien presta y de quien pide (`temper` + `credit`) | **interés** del pan (usura), **quién consigue** préstamo, **hambre** que aguanta el orgulloso, **opinión** del deudor sobre su acreedor |
| Grano comprado entre pueblos (`provision`) | **granero** de los dos, **negocio** del que compra (jornales) y del que vende, **riqueza** de los ricos (derrama o limosna), **pósito** (lo regalado), **relaciones**, pactos y guerras |
| Granero bajo (`temper` + `credit`) | **no se fía pan** hasta que haya grano |
| Préstamo de la ceca y su devolución (`credit` + `mint`) | **más moneda en circulación** al prestar y **menos** al devolver: los precios siguen |
| Año planeado de la vida seguida (`choices`) | llena sus **semanas libres** con actividades que ya existen: jornal, habilidad, saber, ánimo, limosna, opinión; sin efectos propios |
| Tentación de robar (`choices` + `justice`) | la misma tirada para todos; quien tiene escrúpulos se contiene y puede **avisar al dueño** (opinión); los demás roban como siempre |
| Pareja posible (`choices`) | **boda**, espera de seis meses o rechazo (**opinión** de quien fue rechazado); menos bodas inmediatas |
| Sospecha de un hurto que nadie vio (`surprises` + `rumors`), de quien fue robado y de quien se cree el rumor en quinto lugar | negarlo: quien pregunta lo **olvida** o piensa **peor** de ti; pagar: **monedas** a la casa robada, el **rumor** se acaba en todo el pueblo y baja el **respeto**; callar no cambia nada |
| Un menor de 7 a 15 años roba (`minors`), casi siempre por **hambre** | si nadie lo ve, hasta 60 **monedas** pasan de una casa a otra y nace un **rumor**; cuenta para la **guardia** del gobernante como cualquier hurto. Si lo ven no se lleva nada y se le juzga por su edad: aviso (7 a 11), media multa de su casa a la **tesorería** (solo con lo que le sobra del **pan** de hoy), o semanas de trabajo; baja el **respeto** de la familia y del pueblo |
| Semana de trabajo que debe un menor (`minors`) | ocupa su **semana** en lugar del juego, la escuela, su plan o una orden (nunca si está enfermo); no mueve monedas y sube la **opinión** de aquel a quien quiso robar; el **día vivo** lo enseña en esa casa |
| Condena de alguien de casa (`minors`) | durante dos años es un **ejemplo**: otro menor de la casa puede robar «siguiendo el ejemplo de» quien fue condenado |
| Rumor sobre un menor (`rumors` + `minors`) | de quien no ha cumplido 7 años nadie lo repite; de un menor se cree la mitad a quien fue robado, y cuesta la mitad de **opinión**; después corre como cualquier otro. Como todos, baja el **respeto** del pueblo. Sospechar se puede de cualquiera |
| Un menor llega a la edad de responder por sí (`minors`) | el pueblo olvida sus casos, lo que debía y el **respeto** que le quitaron las condenas; lo que costaron los **rumores**, las **opiniones** y los **recuerdos** quedan |
| Ocasión de esconder el gravamen (`surprises` + `justice`) | **tesoro** del pueblo, **multa** si se descubre, **descontento** por lo cobrado (un mes después si la vida seguida tardó en responder); la respuesta vale un año; a la vida seguida solo se le pregunta si lo debido y la multa valen un día de su pan |
| Casa que no puede pagar el pan, deba o no a un prestamista (`surprises` + `credit`) | un vecino que la aprecia **da** de dos a siete días de pan (opinión y respeto), **presta** si no debe ya (deuda entre vecinos, con su impago) o se **niega** (opinión); las monedas compran pan: menos **hambre** en esa casa y menos **impagos** en el pueblo |
| Casa a punto de dejar un pueblo en crisis (`surprises` + `migration`) | casi todas se van; la que se **queda** no lo vuelve a pensar en un año: sigue contando en la **población**, el sitio y el grano del pueblo |
| Alzamiento (`surprises` + `rebellion`) | quien toma partido suma **fuerza** a su bando y puede **morir** por él; al acabar, los vencedores que lo conocen piensan mejor o peor de esa persona |
| Brazos de un pueblo (`hands`) | más o menos **cosecha, pesca, leña y madera, obras y vigilancia**; campos forzados → **la tierra se cansa** y tarda años en volver; pocos en el monte → **frío** en las casas y ninguna casa nueva |
| Brazos de más pagados o forzados (`hands`) | paga: del **tesoro** a los hogares, cada mes; forzados: gratis, con **descontento**, menos **legitimidad** y peor ánimo en las casas pobres |
| Persona al frente de un cargo (`posts`) | su valía sube o baja lo que da el área, o cuántos **evasores** se atrapan; cobra del **tesoro**; nombrar a un familiar por delante de alguien mejor cuesta **opinión** de esa persona y de sus amistades |
| Hambre del año (`discoveries`) | empuja el saber **agrícola** del pueblo |
| Guerra o mala relación entre pueblos (`discoveries`) | corta la **difusión del saber** entre ellos: el pueblo aislado se queda atrás en técnicas |
| Pueblo que se vacía o pierde a sus maestros (`discoveries`) | el saber **decae**, las técnicas se **pierden** y la era puede **retroceder**; condiciones `discovery` de las leyes de era |
| Lo que le pasa a una persona, a su casa, a los suyos o a su pueblo (`psyche`) | **sentimientos y recuerdos**, que con los años cambian el **carácter** |
| Lo que alguien siente (`psyche`) | la **semana** que elige: el miedo ahorra y no va al mercado, la culpa y la gratitud ayudan, el duelo descansa y reza, la rabia pelea → **menos protestas y motines** (el ahorro y la ayuda son la mayor parte conocida; por qué camino, solo se sabe en parte) y menos gente con hambre |
| A quién culpa o agradece (`psyche`) | su **opinión** de esa persona, que no se enfría mientras lo recuerda → amistades que duran más y vuelven a contarse menos |
| Boda, hijo, muerte de la pareja, ascenso, cargo o taller propio (`psyche`) | recuerdos que **no se borran** y pesan más que los demás al cambiar el **carácter** (confianza, apego, amor propio, disciplina) |
| Agravio de alguien querido cuyo nombre se conoce: acusación falsa, impago, ascenso o cargo dado a otro, bando contrario (`psyche`) | **traición**: más rabia y más peso, menos **confianza** para siempre, y la ficha dice qué era esa persona |
| Demasiada carga (`psyche`) | **crisis**: semanas sin trabajar, más fe o menos, o no perdonar nunca a alguien |
| Impago o caída de un banco (`credit` + `psyche`) | **vergüenza** de quien debía y de su casa, algo de **rabia** en sus acreedores, **miedo** en quien tenía ahorros |

## Huecos conocidos (aún sin conectar)

- Desastre → **rumores y culpables** (chivos expiatorios, presagios) por la red de opiniones.
- Desastre → **grupos de interés** (concejo): quién exige diques, quién se opone al gasto.
- Pérdida de cosecha/casas → **quiebras** de los hogares (hay deudas para pan con `credit`, no para casas ni oficios).
- Guerra → campos y casas (hoy solo muertos), refugiados y enfermedad de campaña.
- Hambre → **fuerza de trabajo** (hoy el hambre mata pero no resta brazos).
- Epidemia → **médicos y precio de medicina**, puertos que rechazan barcos sospechosos.
- Socorro → **relación diplomática** (gratitud, deuda de favores).
- Reconstrucción → oficios (carpinteros) y materiales; hoy es solo dinero.
- Muerte masiva → herencias en cadena y funerales que arruinan al hogar.

## Resultado explicado a medias (ablaciones, 8 semillas, 60 años, todas las capas)

Sin la capa: protestas 2 464, motines 742, muertes por hambre 2 323, población 11 302. Con ella:
protestas 2 236, motines 545, hambre 2 031, población 10 829.

1. **Los hurtos nivelan.** Quitar solo el bonus de hurtos tras un desastre devuelve todo a la línea
   base (protestas 2 589, motines 804): un hurto pasa monedas del rico al pobre y nadie se enfada.
2. **Socorro y huida no son la causa**: sin diplomacia o sin migración el efecto sigue.
3. **El eslabón que faltaba (el robo asusta) rompe el siglo.** Presión de descontento por hurto:
   en 60 años lo corrige (−3 %/−4 %), pero en 100 años con `ALL` la población media cae de 1 112 a 843 y
   una semilla acaba con 83 supervivientes (pesos 1 y 2: mínimos 223 y 93). Revertido.
4. **Cerrado, y con otra respuesta** (tras fusionar la capa de economía, 8 semillas, 60 años, todas
   las capas): el efecto de población que veía antes (−11 %) **ya no se reproduce**; dependía de la
   economía fácil de entonces. Hoy las secuelas *suben* la población (7 839 frente a 6 320, +24 %), y la
   presión de descontento no importa (presión 0: 7 762). Lo que sostiene la ganancia, por ablación:
   - **Socorro de aliados**: sin él, 5 717 (por debajo de la línea base). Con escasez real, el grano
     aliado salva vidas.
   - **Hurtos como nivelador**: sin el bonus de hurtos, 6 337 (la línea base): las monedas pasan a los
     pobres y compran pan.
   - Huida y contagio por mar no cambian nada (7 839 y 7 694).
   Lección: **un resultado de ablación vale para el modelo en que se midió**. Hay que repetir las
   mediciones tras fusionar una capa que cambia la economía.
