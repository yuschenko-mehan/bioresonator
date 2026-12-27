"""Writes points.tsv: code, Ukrainian name, pinyin, characters, rule, where (uk), where (en).
Own wording after the WHO standard (2008). Rule: '+' may be stimulated, then the body zone
and cautions; '-' closed, then the reason; '~' too small for an electrode."""

import json, re

P = {}


def p(code, rule, uk, en):
    assert code not in P, code
    P[code] = (rule, uk, en)


O = [
    "",
    "першого",
    "другого",
    "третього",
    "четвертого",
    "п'ятого",
    "шостого",
    "сьомого",
    "восьмого",
    "дев'ятого",
    "десятого",
    "одинадцятого",
    "дванадцятого",
]
OE = [
    "",
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
]
OL = ["", "першому", "другому", "третьому", "четвертому", "п'ятому", "шостому", "сьомому"]
n = lambda x: str(x).replace(".", ",")


def raw(t):
    for l in t.strip().split("\n"):
        a = [x.strip() for x in l.split("|")]
        assert len(a) == 4, l
        p(*a)


raw("""
LU1|-c|Груди збоку зверху, на рівні першого міжребер'я, 6 цунів від середньої лінії, на 1 цунь нижче LU2.|Upper outer chest, level with the first rib space, 6 cun from the midline, 1 cun below LU2.
LU2|-c|Ямка під зовнішнім кінцем ключиці, 6 цунів від середньої лінії.|The hollow under the outer end of the collarbone, 6 cun from the midline.
LU3|+U|Передньозовнішній бік плеча, біля зовнішнього краю біцепса, на 3 цуні нижче передньої складки пахви.|Front outer upper arm, at the outer edge of the biceps, 3 cun below the front armpit fold.
LU4|+U|Біля зовнішнього краю біцепса, на 4 цуні нижче передньої складки пахви.|At the outer edge of the biceps, 4 cun below the front armpit fold.
LU5|+F|Складка ліктя, у ямці з зовнішнього боку сухожилля біцепса.|Elbow crease, in the hollow on the outer side of the biceps tendon.
LU6|+F|Внутрішній бік передпліччя з боку великого пальця, на лінії LU5–LU9, на 7 цунів вище складки зап'ястя.|Inner forearm, thumb side, on the line LU5–LU9, 7 cun above the wrist crease.
LU7|+F|Край передпліччя з боку великого пальця, на 1,5 цуня вище складки зап'ястя, у жолобку між сухожиллями.|Thumb edge of the forearm, 1.5 cun above the wrist crease, in the groove between the tendons.
LU8|+Fa|Між променевою кісткою й променевою артерією, на 1 цунь вище складки зап'ястя.|Between the radius and the radial artery, 1 cun above the wrist crease.
LU9|+Fa|Складка зап'ястя з боку великого пальця, у ямці поруч із місцем, де намацують пульс.|Wrist crease, thumb side, in the hollow beside where the pulse is felt.
LU10|+F|Подушечка великого пальця на долоні, посередині першої п'ясткової кістки, на межі світлої й темної шкіри.|The pad at the base of the thumb, middle of the first hand bone, where pale and darker skin meet.
LU11|~d|Великий палець, біля зовнішнього кута нігтя, 0,1 цуня від нього.|Thumb, 0.1 cun from the outer corner of the nail.
LI1|~d|Вказівний палець, біля кута нігтя з боку великого пальця, 0,1 цуня від нього.|Index finger, 0.1 cun from the corner of the nail on the thumb side.
LI2|~d|Вказівний палець, ямка одразу за суглобом основи, ближче до кінчика, з боку великого пальця.|Index finger, the hollow just beyond the knuckle, towards the tip, on the thumb side.
LI3|+F|Ямка перед суглобом основи вказівного пальця, ближче до зап'ястя, з боку великого пальця.|The hollow just before the index knuckle, towards the wrist, on the thumb side.
LI4|+Fp|Тильний бік кисті, середина другої п'ясткової кістки з боку великого пальця.|Back of the hand, middle of the second hand bone, on the thumb side.
LI5|+F|Зап'ястя з боку великого пальця: ямка між двома сухожиллями, коли великий палець відведено.|Wrist, thumb side: the hollow between two tendons when the thumb is stretched out.
LI6|+F|Лінія LI5–LI11, на 3 цуні вище складки зап'ястя.|On the line LI5–LI11, 3 cun above the wrist crease.
LI7|+F|Лінія LI5–LI11, на 5 цунів вище складки зап'ястя.|On the line LI5–LI11, 5 cun above the wrist crease.
LI8|+F|Лінія LI5–LI11, на 4 цуні нижче складки ліктя.|On the line LI5–LI11, 4 cun below the elbow crease.
LI9|+F|Лінія LI5–LI11, на 3 цуні нижче складки ліктя.|On the line LI5–LI11, 3 cun below the elbow crease.
LI10|+F|Лінія LI5–LI11, на 2 цуні нижче складки ліктя.|On the line LI5–LI11, 2 cun below the elbow crease.
LI11|+F|Зовнішній бік ліктя, посередині між LU5 і зовнішнім виступом плечової кістки.|Outer elbow, midway between LU5 and the outer bump of the upper arm bone.
LI12|+U|Над зовнішнім виступом плечової кістки біля ліктя, перед кістковим гребенем.|Above the outer bump of the upper arm bone at the elbow, in front of its ridge.
LI13|+U|Зовнішній бік плеча, лінія LI11–LI15, на 3 цуні вище складки ліктя.|Outer upper arm, on the line LI11–LI15, 3 cun above the elbow crease.
LI14|+U|Зовнішній бік плеча, перед краєм дельтоподібного м'яза, на 7 цунів вище LI11.|Outer upper arm, just in front of the edge of the deltoid, 7 cun above LI11.
LI15|+U|Плечовий суглоб: передня з двох ямок, що з'являються, коли руку підняти вбік.|Shoulder joint: the front one of the two hollows that appear when the arm is raised sideways.
LI16|-k|Верх плеча, ямка між зовнішнім кінцем ключиці й остю лопатки.|Top of the shoulder, the hollow between the outer end of the collarbone and the spine of the shoulder blade.
LI17|-n|Шия збоку, на рівні перснеподібного хряща, за грудинно-ключично-соскоподібним м'язом.|Side of the neck, level with the cricoid cartilage, behind the large neck muscle.
LI18|-n|Шия збоку, на рівні верхнього краю щитоподібного хряща, між двома головками м'яза.|Side of the neck, level with the top of the thyroid cartilage, between the two heads of the neck muscle.
LI19|-h|Під краєм ніздрі, на рівні середини жолобка над губою.|Below the edge of the nostril, level with the middle of the groove above the lip.
LI20|-h|Носогубна складка, на рівні середини крила носа.|The nose-to-mouth fold, level with the middle of the nostril wing.
ST1|-e|Між оком і нижнім краєм очниці, прямо під зіницею.|Between the eyeball and the lower rim of the socket, straight below the pupil.
ST2|-e|Ямка в кістці під очницею, прямо під зіницею.|The hollow in the bone below the socket, straight below the pupil.
ST3|-h|Прямо під зіницею, на рівні нижнього краю крила носа.|Straight below the pupil, level with the lower edge of the nostril wing.
ST4|-h|0,4 цуня вбік від кута рота.|0.4 cun to the side of the corner of the mouth.
ST5|-n|Нижня щелепа, перед жувальним м'язом, де чути пульс лицьової артерії.|Lower jaw, in front of the chewing muscle, where the facial artery pulses.
ST6|-h|На ширину пальця вперед і вгору від кута нижньої щелепи, де м'яз випинається при стисканні зубів.|One finger width forward and up from the angle of the jaw, where the muscle bulges when the teeth clench.
ST7|-h|Перед вухом, ямка між виличною дугою й вирізкою нижньої щелепи.|In front of the ear, the hollow between the cheekbone arch and the notch of the jaw.
ST8|-h|Кут лоба, 0,5 цуня вище лінії волосся, 4,5 цуня від середньої лінії.|Corner of the forehead, 0.5 cun above the hairline, 4.5 cun from the midline.
ST9|-n|Шия спереду, на рівні верху щитоподібного хряща, над сонною артерією.|Front of the neck, level with the top of the thyroid cartilage, over the carotid artery.
ST10|-n|Шия спереду, на рівні перснеподібного хряща, перед великим м'язом шиї.|Front of the neck, level with the cricoid cartilage, in front of the large neck muscle.
ST11|-n|Низ шиї, над внутрішнім кінцем ключиці, між двома головками м'яза.|Base of the neck, above the inner end of the collarbone, between the two heads of the muscle.
ST12|-n|Велика ямка над ключицею, 4 цуні від середньої лінії.|The large hollow above the collarbone, 4 cun from the midline.
ST13|-c|Під ключицею, 4 цуні від середньої лінії.|Below the collarbone, 4 cun from the midline.
ST17|-c|Центр соска. У чоловіків він лежить у четвертому міжребер'ї, у жінок його висота різна.|Centre of the nipple. In men it lies in the fourth rib space; in women its height varies.
ST18|-c|П'яте міжребер'я, 4 цуні від середньої лінії. У чоловіків прямо під соском, у жінок посередині складки під груддю.|Fifth rib space, 4 cun from the midline. In men straight below the nipple, in women the middle of the crease under the breast.
ST30|-g|Пах, на рівні верхнього краю лобка, 2 цуні від середньої лінії, над стегновою артерією.|Groin, level with the upper edge of the pubic bone, 2 cun from the midline, over the femoral artery.
ST31|+T|Верх стегна спереду, у ямці між трьома м'язами, приблизно на рівні низу лобка.|Top of the front thigh, in the hollow between three muscles, about level with the bottom of the pubic bone.
ST32|+T|Стегно спереду збоку, на 6 цунів вище верху колінної чашечки.|Front outer thigh, 6 cun above the top of the kneecap.
ST33|+T|Стегно спереду збоку, на 3 цуні вище верху колінної чашечки.|Front outer thigh, 3 cun above the top of the kneecap.
ST34|+T|Стегно спереду збоку, на 2 цуні вище верху колінної чашечки.|Front outer thigh, 2 cun above the top of the kneecap.
ST35|+K|Ямка під чашечкою з зовнішнього боку зв'язки, коли коліно зігнуте.|The hollow below the kneecap on the outer side of the ligament, with the knee bent.
ST36|+C|Гомілка спереду збоку, на 3 цуні нижче ST35, на ширину пальця від гребеня кістки.|Front outer shin, 3 cun below ST35, one finger width from the crest of the bone.
ST37|+C|На 6 цунів нижче ST35, на лінії ST35–ST41.|6 cun below ST35, on the line ST35–ST41.
ST38|+C|На 8 цунів нижче ST35, на лінії ST35–ST41.|8 cun below ST35, on the line ST35–ST41.
ST39|+C|На 9 цунів нижче ST35, на лінії ST35–ST41.|9 cun below ST35, on the line ST35–ST41.
ST40|+C|Зовнішній бік гомілки, на 8 цунів вище зовнішньої кісточки, на ширину пальця назовні від ST38.|Outer shin, 8 cun above the outer ankle bone, one finger width outward of ST38.
ST41|+O|Перед гомілковостопним суглобом, посередині, у ямці між двома сухожиллями.|Front of the ankle joint, in the middle, in the hollow between two tendons.
ST42|+Oa|Верх стопи, найвища частина склепіння, де чути пульс.|Top of the foot, the highest part of the arch, where a pulse is felt.
ST43|+O|Верх стопи, ямка між другою і третьою плесновими кістками, перед суглобами пальців.|Top of the foot, the hollow between the second and third foot bones, just before the toe joints.
ST44|~d|Між другим і третім пальцями стопи, за краєм перетинки.|Between the second and third toes, behind the edge of the web.
ST45|~d|Другий палець стопи, 0,1 цуня від зовнішнього кута нігтя.|Second toe, 0.1 cun from the outer corner of the nail.
SP1|~d|Великий палець стопи, 0,1 цуня від внутрішнього кута нігтя.|Big toe, 0.1 cun from the inner corner of the nail.
SP2|~d|Великий палець стопи, ямка за суглобом основи, ближче до кінчика, з внутрішнього боку.|Big toe, the hollow beyond the base joint, towards the tip, on the inner side.
SP3|+O|Внутрішній край стопи, ямка одразу за суглобом великого пальця, ближче до п'яти.|Inner edge of the foot, the hollow just behind the big toe joint, towards the heel.
SP4|+O|Внутрішній край стопи, спереду під основою першої плеснової кістки.|Inner edge of the foot, in front of and below the base of the first foot bone.
SP5|+O|Ямка спереду й знизу від внутрішньої кісточки, посередині до виступу човноподібної кістки.|The hollow in front of and below the inner ankle bone, midway to the bump of the navicular bone.
SP6|+Cp|Внутрішній бік гомілки, на 3 цуні вище кісточки, за краєм кістки.|Inner side of the lower leg, 3 cun above the ankle bone, behind the edge of the shin bone.
SP7|+C|Внутрішній бік гомілки, на 6 цунів вище кісточки, за краєм кістки.|Inner side of the lower leg, 6 cun above the ankle bone, behind the edge of the shin bone.
SP8|+C|Внутрішній бік гомілки, на 3 цуні нижче SP9, за краєм кістки.|Inner side of the lower leg, 3 cun below SP9, behind the edge of the shin bone.
SP9|+C|Внутрішній бік коліна, у кутку під голівкою великої гомілкової кістки.|Inner side of the knee, in the corner under the head of the shin bone.
SP10|+T|Стегно зсередини, на 2 цуні вище верху чашечки, на вершині м'яза.|Inner thigh, 2 cun above the top of the kneecap, on the bulge of the muscle.
SP11|+Ta|Внутрішній бік стегна, на третині шляху від SP12 до верху чашечки, поруч зі стегновою артерією.|Inner thigh, one third of the way from SP12 to the top of the kneecap, beside the femoral artery.
SP12|-g|Пахова складка, назовні від стегнової артерії.|Groin crease, on the outer side of the femoral artery.
SP13|-b|Живіт, на 4,3 цуня нижче пупка, 4 цуні від середньої лінії.|Abdomen, 4.3 cun below the navel, 4 cun from the midline.
SP14|-b|Живіт, на 1,3 цуня нижче пупка, 4 цуні від середньої лінії.|Abdomen, 1.3 cun below the navel, 4 cun from the midline.
SP15|-b|Живіт на рівні пупка, 4 цуні від нього.|Abdomen, level with the navel, 4 cun from it.
SP16|-b|Живіт, на 3 цуні вище пупка, 4 цуні від середньої лінії.|Abdomen, 3 cun above the navel, 4 cun from the midline.
SP21|-c|Бік грудної клітки під пахвою, шосте міжребер'я.|Side of the chest below the armpit, sixth rib space.
HT1|-a|Центр пахви, над пульсом артерії.|Centre of the armpit, over the pulse.
HT2|-a|Внутрішній бік плеча, на 3 цуні вище складки ліктя, поруч із біцепсом.|Inner upper arm, 3 cun above the elbow crease, beside the biceps.
HT3|+Fu|Внутрішній бік ліктя, між кінцем складки й внутрішнім виступом кістки.|Inner elbow, between the end of the crease and the inner bump of the bone.
HT4|+F|Внутрішній бік передпліччя з боку мізинця, на 1,5 цуня вище складки зап'ястя, біля сухожилля.|Inner forearm, little finger side, 1.5 cun above the wrist crease, beside the tendon.
HT5|+F|Там само, на 1 цунь вище складки зап'ястя.|On the same line, 1 cun above the wrist crease.
HT6|+F|Там само, на 0,5 цуня вище складки зап'ястя.|On the same line, 0.5 cun above the wrist crease.
HT7|+F|Складка зап'ястя з боку мізинця, у ямці біля сухожилля.|Wrist crease, little finger side, in the hollow beside the tendon.
HT8|+F|Долоня, між четвертою і п'ятою п'ястковими кістками, куди торкається мізинець у кулаці.|Palm, between the fourth and fifth hand bones, where the little finger touches in a fist.
HT9|~d|Мізинець, 0,1 цуня від кута нігтя з боку безіменного пальця.|Little finger, 0.1 cun from the corner of the nail on the ring finger side.
SI1|~d|Мізинець, 0,1 цуня від зовнішнього кута нігтя.|Little finger, 0.1 cun from the outer corner of the nail.
SI2|~d|Мізинець, ямка за суглобом основи, ближче до кінчика, по зовнішньому краю.|Little finger, the hollow beyond the knuckle, towards the tip, on the outer edge.
SI3|+F|Край кисті, ямка одразу за суглобом мізинця, ближче до зап'ястя, у кінці складки долоні.|Edge of the hand, the hollow just before the little finger knuckle, towards the wrist, at the end of the palm crease.
SI4|+F|Край кисті, ямка між основою п'ятої п'ясткової кістки й кісткою зап'ястя.|Edge of the hand, the hollow between the base of the fifth hand bone and the wrist bone.
SI5|+F|Край зап'ястя з боку мізинця, ямка за відростком ліктьової кістки.|Edge of the wrist, little finger side, the hollow beyond the tip of the ulna.
SI6|+F|Тильний бік передпліччя, ямка біля голівки ліктьової кістки, на 1 цунь вище складки зап'ястя.|Back of the forearm, the hollow beside the head of the ulna, 1 cun above the wrist crease.
SI7|+F|Край передпліччя з боку мізинця, на 5 цунів вище складки зап'ястя.|Little finger edge of the forearm, 5 cun above the wrist crease.
SI8|+Fu|Жолобок між ліктьовим відростком і внутрішнім виступом: там, де б'ються «струмком».|The groove between the point of the elbow and its inner bump: the funny bone.
SI9|-c|Ззаду під плечовим суглобом, на 1 цунь вище задньої складки пахви.|Behind and below the shoulder joint, 1 cun above the back armpit fold.
SI10|-c|Над задньою складкою пахви, одразу під остю лопатки.|Above the back armpit fold, just under the spine of the shoulder blade.
SI11|-c|Середина лопатки, на третині шляху від її ості до нижнього кута.|Middle of the shoulder blade, one third of the way from its spine to its lower corner.
SI12|-c|Лопатка, над серединою її ості.|Shoulder blade, above the middle of its spine.
SI13|-c|Лопатка, над внутрішнім кінцем її ості.|Shoulder blade, above the inner end of its spine.
SI14|-c|Спина, на рівні першого грудного хребця, 3 цуні від середньої лінії.|Back, level with the first chest vertebra, 3 cun from the midline.
SI15|-k|Основа шиї ззаду, на рівні сьомого шийного хребця, 2 цуні від середньої лінії.|Base of the neck behind, level with the seventh neck vertebra, 2 cun from the midline.
SI16|-n|Шия збоку, за великим м'язом, на рівні верху щитоподібного хряща.|Side of the neck, behind the large muscle, level with the top of the thyroid cartilage.
SI17|-n|Шия, за кутом нижньої щелепи, перед великим м'язом.|Neck, behind the angle of the jaw, in front of the large muscle.
SI18|-h|Ямка під виличною кісткою, прямо під зовнішнім кутом ока.|The hollow under the cheekbone, straight below the outer corner of the eye.
SI19|-h|Перед козелком вуха, ямка, що з'являється при відкритому роті.|In front of the small flap of the ear, the hollow that appears when the mouth opens.
BL1|-e|Ямка трохи вище внутрішнього кута ока.|The hollow just above the inner corner of the eye.
BL2|-e|Ямка біля внутрішнього кінця брови.|The hollow at the inner end of the eyebrow.
BL3|-h|0,5 цуня вище лінії волосся, над внутрішнім кінцем брови.|0.5 cun above the hairline, above the inner end of the eyebrow.
BL9|-h|Потилиця, на рівні верху потиличного виступу, 1,3 цуня від середньої лінії.|Back of the head, level with the top of the bony bump, 1.3 cun from the midline.
BL10|-k|Шия ззаду, на рівні другого шийного хребця, біля зовнішнього краю трапецієподібного м'яза.|Back of the neck, level with the second neck vertebra, at the outer edge of the trapezius.
BL35|-g|0,5 цуня вбік від кінчика куприка.|0.5 cun to the side of the tip of the tailbone.
BL36|+T|Середина складки під сідницею.|Middle of the crease under the buttock.
BL37|+T|Стегно ззаду, на 6 цунів нижче складки під сідницею.|Back of the thigh, 6 cun below the crease under the buttock.
BL38|+K|Стегно ззаду, на 1 цунь вище підколінної складки, біля зовнішнього сухожилля.|Back of the thigh, 1 cun above the knee crease, beside the outer tendon.
BL39|+Kv|Підколінна складка, біля внутрішнього краю зовнішнього сухожилля.|Knee crease, at the inner edge of the outer tendon.
BL40|+Kv|Середина підколінної складки.|Middle of the crease behind the knee.
BL55|+C|Литка, на 2 цуні нижче підколінної складки, посередині.|Calf, 2 cun below the knee crease, in the middle.
BL56|+C|Литка, на 5 цунів нижче підколінної складки, між двома черевцями м'яза.|Calf, 5 cun below the knee crease, between the two bellies of the muscle.
BL57|+C|Задній бік гомілки посередині, де литковий м'яз переходить у сухожилля.|Middle of the back of the leg, where the calf muscle turns into tendon.
BL58|+C|Зовнішній бік литки, на 7 цунів вище BL60, біля нижнього краю м'яза.|Outer calf, 7 cun above BL60, at the lower edge of the muscle.
BL59|+C|На 3 цуні вище BL60, між малою гомілковою кісткою й ахілловим сухожиллям.|3 cun above BL60, between the fibula and the Achilles tendon.
BL60|+Op|Ямка між зовнішньою кісточкою й ахілловим сухожиллям.|The hollow between the outer ankle bone and the Achilles tendon.
BL61|+O|Зовнішній бік п'яти, під BL60, на межі світлої й темної шкіри.|Outer heel, below BL60, where pale and darker skin meet.
BL62|+O|Ямка просто під зовнішньою кісточкою.|The hollow straight below the outer ankle bone.
BL63|+O|Зовнішній бік стопи, під переднім краєм кісточки, за основою п'ятої плеснової кістки.|Outer foot, below the front edge of the ankle bone, behind the base of the fifth foot bone.
BL64|+O|Зовнішній край стопи, перед виступом основи п'ятої плеснової кістки.|Outer edge of the foot, in front of the bump at the base of the fifth foot bone.
BL65|+O|Зовнішній край стопи, одразу за суглобом мізинця, ближче до п'яти.|Outer edge of the foot, just behind the little toe joint, towards the heel.
BL66|~d|Мізинець стопи, ямка за суглобом основи, ближче до кінчика.|Little toe, the hollow beyond the base joint, towards the tip.
BL67|~d|Мізинець стопи, 0,1 цуня від зовнішнього кута нігтя. Традиція забороняє її під час вагітності.|Little toe, 0.1 cun from the outer corner of the nail. Tradition forbids it in pregnancy.
KI1|+O|Підошва, ямка в передній третині, коли пальці підігнуті.|Sole, the hollow in the front third when the toes are curled.
KI2|+O|Внутрішній бік стопи, під виступом човноподібної кістки.|Inner side of the foot, below the bump of the navicular bone.
KI3|+O|Ямка між внутрішньою кісточкою й ахілловим сухожиллям.|The hollow between the inner ankle bone and the Achilles tendon.
KI4|+O|Внутрішній бік стопи, над п'ятковою кісткою, перед краєм ахіллового сухожилля.|Inner side of the foot, above the heel bone, in front of the edge of the Achilles tendon.
KI5|+O|На 1 цунь нижче KI3, ямка на внутрішньому боці п'яти.|1 cun below KI3, the hollow on the inner side of the heel.
KI6|+O|Ямка на 1 цунь нижче кінчика внутрішньої кісточки.|The hollow 1 cun below the tip of the inner ankle bone.
KI7|+C|Внутрішній бік гомілки, на 2 цуні вище кісточки, перед ахілловим сухожиллям.|Inner side of the lower leg, 2 cun above the ankle bone, in front of the Achilles tendon.
KI8|+C|На 2 цуні вище кісточки, у ямці за краєм великої гомілкової кістки, трохи попереду KI7.|2 cun above the ankle bone, in the hollow behind the edge of the shin bone, a little in front of KI7.
KI9|+C|Внутрішній бік гомілки, на 5 цунів вище KI3, між литкою й сухожиллям.|Inner side of the lower leg, 5 cun above KI3, between the calf and the tendon.
KI10|+Kv|Підколінна складка з внутрішнього боку, біля сухожилля.|Knee crease on the inner side, beside the tendon.
KI27|-c|Під ключицею, 2 цуні від середньої лінії.|Below the collarbone, 2 cun from the midline.
PC1|-c|Четверте міжребер'я, 5 цунів від середньої лінії, збоку від соска.|Fourth rib space, 5 cun from the midline, to the side of the nipple.
PC2|-a|Внутрішній бік плеча, на 2 цуні нижче передньої складки пахви, між головками біцепса.|Inner upper arm, 2 cun below the front armpit fold, between the heads of the biceps.
PC3|+Fa|Складка ліктя, ямка з внутрішнього боку сухожилля біцепса.|Elbow crease, the hollow on the inner side of the biceps tendon.
PC4|+F|Внутрішній бік передпліччя, на 5 цунів вище складки зап'ястя, між двома сухожиллями.|Inner forearm, 5 cun above the wrist crease, between the two tendons.
PC5|+F|Внутрішній бік передпліччя, на 3 цуні вище складки зап'ястя, між двома сухожиллями.|Inner forearm, 3 cun above the wrist crease, between the two tendons.
PC6|+F|Внутрішній бік передпліччя, на 2 цуні вище складки зап'ястя, між двома сухожиллями.|Inner forearm, 2 cun above the wrist crease, between the two tendons.
PC7|+F|Середина складки зап'ястя, між двома сухожиллями.|Middle of the wrist crease, between the two tendons.
PC8|+F|Центр долоні, біля третьої п'ясткової кістки, куди торкається середній палець у кулаці.|Centre of the palm, beside the third hand bone, where the middle finger touches in a fist.
PC9|~d|Самий кінчик середнього пальця.|The very tip of the middle finger.
TE1|~d|Безіменний палець, 0,1 цуня від кута нігтя з боку мізинця.|Ring finger, 0.1 cun from the corner of the nail on the little finger side.
TE2|~d|Тильний бік кисті, між безіменним пальцем і мізинцем, над краєм перетинки.|Back of the hand, between the ring and little fingers, above the edge of the web.
TE3|+F|Тильний бік кисті, ямка між четвертою і п'ятою п'ястковими кістками, одразу за суглобами.|Back of the hand, the hollow between the fourth and fifth hand bones, just behind the knuckles.
TE4|+F|Тильний бік зап'ястя, ямка з боку мізинця від сухожиль, що розгинають пальці.|Back of the wrist, the hollow on the little finger side of the tendons that straighten the fingers.
TE5|+F|Тильний бік передпліччя, на 2 цуні вище складки зап'ястя, між двома кістками.|Back of the forearm, 2 cun above the wrist crease, between the two bones.
TE6|+F|Тильний бік передпліччя, на 3 цуні вище складки зап'ястя, між двома кістками.|Back of the forearm, 3 cun above the wrist crease, between the two bones.
TE7|+F|На рівні TE6, але ближче до ліктьової кістки, з боку мізинця.|Level with TE6 but closer to the ulna, on the little finger side.
TE8|+F|Тильний бік передпліччя, на 4 цуні вище складки зап'ястя, між двома кістками.|Back of the forearm, 4 cun above the wrist crease, between the two bones.
TE9|+F|Тильний бік передпліччя, на 5 цунів нижче кінчика ліктя, між двома кістками.|Back of the forearm, 5 cun below the point of the elbow, between the two bones.
TE10|+U|Ямка на 1 цунь вище кінчика ліктя.|The hollow 1 cun above the point of the elbow.
TE11|+U|Задній бік плеча, на 2 цуні вище кінчика ліктя.|Back of the upper arm, 2 cun above the point of the elbow.
TE12|+U|Задній бік плеча, на 5 цунів вище кінчика ліктя.|Back of the upper arm, 5 cun above the point of the elbow.
TE13|+U|Задній бік плеча, біля нижнього краю дельтоподібного м'яза, на 3 цуні нижче кута акроміона.|Back of the upper arm, at the lower edge of the deltoid, 3 cun below the corner of the shoulder bone.
TE14|+U|Плечовий суглоб: задня з двох ямок, що з'являються, коли руку підняти вбік.|Shoulder joint: the back one of the two hollows that appear when the arm is raised sideways.
TE15|-k|Над верхнім внутрішнім кутом лопатки.|Above the upper inner corner of the shoulder blade.
TE16|-n|Шия, на рівні кута нижньої щелепи, за великим м'язом.|Neck, level with the angle of the jaw, behind the large muscle.
TE17|-n|За мочкою вуха, ямка перед соскоподібним відростком.|Behind the ear lobe, the hollow in front of the mastoid bone.
TE18|-h|За вухом, центр соскоподібного відростка.|Behind the ear, centre of the mastoid bone.
TE19|-h|За вухом, вище TE18, на третині шляху від TE20 до TE17.|Behind the ear, above TE18, one third of the way from TE20 to TE17.
TE20|-h|Голова, просто над верхівкою вуха.|Head, just above the tip of the ear.
TE21|-h|Перед вирізкою над козелком вуха, ямка при відкритому роті.|In front of the notch above the ear flap, the hollow when the mouth opens.
TE22|-h|Скроня, перед коренем вуха, за поверхневою скроневою артерією.|Temple, in front of the root of the ear, behind the temporal artery.
TE23|-e|Ямка біля зовнішнього кінця брови.|The hollow at the outer end of the eyebrow.
GB1|-e|Ямка на 0,5 цуня назовні від зовнішнього кута ока.|The hollow 0.5 cun outward from the outer corner of the eye.
GB2|-h|Перед вирізкою під козелком вуха, ямка при відкритому роті.|In front of the notch below the ear flap, the hollow when the mouth opens.
GB3|-h|Ямка над серединою виличної дуги, над ST7.|The hollow above the middle of the cheekbone arch, above ST7.
GB4|-h|Скроня, чверть шляху від ST8 до GB7 вздовж лінії волосся.|Temple, a quarter of the way from ST8 to GB7 along the hairline.
GB5|-h|Скроня, середина шляху від ST8 до GB7.|Temple, halfway from ST8 to GB7.
GB6|-h|Скроня, три чверті шляху від ST8 до GB7.|Temple, three quarters of the way from ST8 to GB7.
GB7|-h|Скроня перед вухом, на рівні його верхівки, біля лінії волосся.|Temple in front of the ear, level with its tip, at the hairline.
GB8|-h|На 1,5 цуня вище лінії волосся, просто над верхівкою вуха.|1.5 cun above the hairline, straight above the tip of the ear.
GB9|-h|На 2 цуні вище лінії волосся, над заднім краєм кореня вуха.|2 cun above the hairline, above the back edge of the root of the ear.
GB10|-h|За вухом, на третині дуги від GB9 до GB12.|Behind the ear, one third of the curve from GB9 to GB12.
GB11|-h|За вухом, на двох третинах дуги від GB9 до GB12.|Behind the ear, two thirds of the curve from GB9 to GB12.
GB12|-k|Ямка ззаду й знизу від соскоподібного відростка.|The hollow behind and below the mastoid bone.
GB13|-h|0,5 цуня вище лінії волосся, 3 цуні від середньої лінії.|0.5 cun above the hairline, 3 cun from the midline.
GB14|-h|Лоб, на 1 цунь вище брови, над зіницею.|Forehead, 1 cun above the eyebrow, above the pupil.
GB19|-h|Потилиця, на рівні верху потиличного виступу, над GB20.|Back of the head, level with the top of the bony bump, above GB20.
GB20|-k|Під потиличною кісткою, ямка між двома великими м'язами шиї.|Below the back of the skull, the hollow between the two large neck muscles.
GB21|-k|Верх плеча, посередині між сьомим шийним хребцем і зовнішнім кінцем плеча.|Top of the shoulder, midway between the seventh neck vertebra and the outer end of the shoulder.
GB22|-c|Бік грудної клітки під пахвою, четверте міжребер'я.|Side of the chest below the armpit, fourth rib space.
GB23|-c|Четверте міжребер'я, на 1 цунь попереду GB22.|Fourth rib space, 1 cun in front of GB22.
GB24|-c|Сьоме міжребер'я, 4 цуні від середньої лінії.|Seventh rib space, 4 cun from the midline.
GB25|-b|Біля вільного кінця дванадцятого ребра.|Beside the free end of the twelfth rib.
GB26|-b|Бік живота на рівні пупка, під кінцем одинадцятого ребра.|Side of the abdomen, level with the navel, below the end of the eleventh rib.
GB27|-b|На 3 цуні нижче рівня пупка, з внутрішнього боку від передньої верхньої ості таза.|3 cun below the level of the navel, on the inner side of the front hip bone.
GB28|-b|На 0,5 цуня нижче й досередини від передньої верхньої ості таза.|0.5 cun below and inward of the front hip bone.
GB29|+T|Бік стегна, посередині між передньою верхньою остю таза й великим вертлюгом.|Side of the hip, midway between the front hip bone and the bony bump of the thigh.
GB30|+B|Сідниця, на третині шляху від великого вертлюга до крижової щілини.|Buttock, one third of the way from the bony bump of the thigh to the base of the sacrum.
GB31|+T|Бік стегна, куди сягає кінчик середнього пальця опущеної руки.|Side of the thigh, where the tip of the middle finger reaches when the arm hangs.
GB32|+T|Бік стегна, на 7 цунів вище підколінної складки.|Side of the thigh, 7 cun above the knee crease.
GB33|+K|Зовнішній бік коліна, ямка над і за виступом стегнової кістки.|Outer side of the knee, the hollow above and behind the bump of the thigh bone.
GB34|+C|Ямка спереду й знизу від голівки малої гомілкової кістки.|The hollow in front of and below the head of the fibula.
GB35|+C|На 7 цунів вище зовнішньої кісточки, за малою гомілковою кісткою.|7 cun above the outer ankle bone, behind the fibula.
GB36|+C|На 7 цунів вище зовнішньої кісточки, перед малою гомілковою кісткою.|7 cun above the outer ankle bone, in front of the fibula.
GB37|+C|На 5 цунів вище зовнішньої кісточки, перед малою гомілковою кісткою.|5 cun above the outer ankle bone, in front of the fibula.
GB38|+C|На 4 цуні вище зовнішньої кісточки, перед малою гомілковою кісткою.|4 cun above the outer ankle bone, in front of the fibula.
GB39|+C|На 3 цуні вище зовнішньої кісточки, перед малою гомілковою кісткою.|3 cun above the outer ankle bone, in front of the fibula.
GB40|+O|Ямка спереду й знизу від зовнішньої кісточки.|The hollow in front of and below the outer ankle bone.
GB41|+O|Верх стопи, місце, де сходяться четверта і п'ята плеснові кістки, збоку від сухожилля мізинця.|Top of the foot, where the fourth and fifth foot bones meet, beside the little toe tendon.
GB42|+O|Верх стопи, між четвертою і п'ятою плесновими кістками, перед суглобами пальців.|Top of the foot, between the fourth and fifth foot bones, just before the toe joints.
GB43|~d|Між четвертим і п'ятим пальцями стопи, за краєм перетинки.|Between the fourth and fifth toes, behind the edge of the web.
GB44|~d|Четвертий палець стопи, 0,1 цуня від зовнішнього кута нігтя.|Fourth toe, 0.1 cun from the outer corner of the nail.
LR1|~d|Великий палець стопи, 0,1 цуня від кута нігтя з боку другого пальця.|Big toe, 0.1 cun from the corner of the nail on the second toe side.
LR2|~d|Між великим і другим пальцями стопи, за краєм перетинки.|Between the big and second toes, behind the edge of the web.
LR3|+O|Верх стопи, у ямці, де сходяться кістки великого й другого пальців.|Top of the foot, in the hollow where the bones of the big and second toes meet.
LR4|+O|Перед внутрішньою кісточкою, ямка біля сухожилля.|In front of the inner ankle bone, the hollow beside the tendon.
LR5|+C|Середина внутрішньої поверхні гомілкової кістки, на 5 цунів вище кісточки.|Middle of the inner face of the shin bone, 5 cun above the ankle bone.
LR6|+C|Середина внутрішньої поверхні гомілкової кістки, на 7 цунів вище кісточки.|Middle of the inner face of the shin bone, 7 cun above the ankle bone.
LR7|+C|Внутрішній бік гомілки, на 1 цунь позаду SP9.|Inner side of the lower leg, 1 cun behind SP9.
LR8|+K|Внутрішній кінець підколінної складки, ямка біля сухожиль.|Inner end of the knee crease, the hollow beside the tendons.
LR9|+T|Внутрішній бік стегна, на 4 цуні вище верху чашечки, між двома м'язами.|Inner thigh, 4 cun above the top of the kneecap, between two muscles.
LR10|-g|Внутрішній бік стегна, на 3 цуні нижче ST30, над артерією.|Inner thigh, 3 cun below ST30, over the artery.
LR11|-g|Внутрішній бік стегна, на 2 цуні нижче ST30.|Inner thigh, 2 cun below ST30.
LR12|-g|Пах, на рівні нижнього краю лобка, 2,5 цуня від середньої лінії.|Groin, level with the lower edge of the pubic bone, 2.5 cun from the midline.
LR13|-b|Бік живота, під кінцем одинадцятого ребра.|Side of the abdomen, below the end of the eleventh rib.
LR14|-c|Шосте міжребер'я, 4 цуні від середньої лінії.|Sixth rib space, 4 cun from the midline.
GV1|-g|Під кінчиком куприка, посередині до заднього проходу.|Below the tip of the tailbone, midway to the anus.
GV2|-s|Крижова щілина над куприком.|The opening of the sacrum above the tailbone.
GV14|-k|Основа шиї, під остистим відростком сьомого шийного хребця.|Base of the neck, below the spinous process of the seventh neck vertebra.
GV15|-k|Шия ззаду, ямка над другим шийним хребцем.|Back of the neck, the hollow above the second neck vertebra.
GV16|-k|Просто під потиличним виступом, у ямці між м'язами.|Just below the bony bump at the back of the skull, in the hollow between the muscles.
GV17|-h|Ямка над потиличним виступом.|The hollow above the bony bump at the back of the skull.
GV25|-h|Кінчик носа.|The tip of the nose.
GV26|-h|Середина жолобка між носом і верхньою губою.|Middle of the groove between the nose and the upper lip.
GV27|-h|Середина горбка верхньої губи.|Middle of the bump of the upper lip.
GV28|-h|У роті, де вуздечка верхньої губи переходить у ясна.|Inside the mouth, where the fold of the upper lip meets the gum.
CV1|-g|Промежина. У чоловіків посередині між заднім проходом і калиткою, у жінок між заднім проходом і задньою спайкою статевих губ.|The perineum. In men midway between the anus and the scrotum, in women between the anus and the back join of the labia.
CV2|-g|Верхній край лобка, посередині.|Upper edge of the pubic bone, on the midline.
CV8|-b|Центр пупка.|Centre of the navel.
CV15|-c|На 1 цунь нижче місця, де грудина переходить у мечоподібний відросток.|1 cun below where the breastbone meets its lower tip.
CV16|-c|Місце, де грудина переходить у мечоподібний відросток.|Where the breastbone meets its lower tip.
CV21|-c|На 1 цунь нижче ямки над грудиною.|1 cun below the notch above the breastbone.
CV22|-n|Ямка над грудиною.|The notch above the breastbone.
CV23|-n|Шия спереду, над під'язиковою кісткою.|Front of the neck, above the hyoid bone.
CV24|-h|Ямка між нижньою губою й підборіддям.|The hollow between the lower lip and the chin.
""")


def spine(code, rule, lv, side, row):
    if lv[0] == "S":
        uk = f"Крижі, на рівні {O[int(lv[1:])]} крижового отвору"
        en = f"Sacrum, level with the {OE[int(lv[1:])]} opening"
    else:
        g = {"T": ("грудного", "chest"), "L": ("поперекового", "lumbar")}[lv[0]]
        k = int(lv[1:])
        w = "Спина" if lv[0] == "T" else "Поперек"
        we = "Back" if lv[0] == "T" else "Lower back"
        uk = f"{w}, під остистим відростком {O[k]} {g[0]} хребця"
        en = f"{we}, below the spinous process of the {OE[k]} {g[1]} vertebra"
    p(
        code,
        rule,
        uk
        + (
            f", {n(side)} цуня від середньої лінії."
            if side == 1.5
            else f", {n(side)} цуні від середньої лінії."
            if side
            else ", на середній лінії."
        ),
        en + (f", {side} cun from the midline." if side else ", on the midline."),
    )


for i, l in zip(range(11, 31), "T1 T2 T3 T4 T5 T6 T7 T9 T10 T11 T12 L1 L2 L3 L4 L5 S1 S2 S3 S4".split()):
    spine(f"BL{i}", "-c" if l[0] == "T" else "+Bp" if l[0] == "S" else "+B", l, 1.5, 1)
for i in range(1, 5):
    p(
        f"BL{30 + i}",
        "+Bp",
        f"Крижі, над {['', 'першим', 'другим', 'третім', 'четвертим'][i]} крижовим отвором.",
        f"Sacrum, over its {OE[i]} opening.",
    )
for i, l in zip(range(41, 55), "T2 T3 T4 T5 T6 T7 T9 T10 T11 T12 L1 L2 S2 S4".split()):
    spine(f"BL{i}", "-c" if l[0] == "T" else "+Bp" if l[0] == "S" else "+B", l, 3, 2)
for i, l in zip(range(3, 14), "L4 L2 L1 T11 T10 T9 T7 T6 T5 T3 T1".split()):
    spine(f"GV{i}", "-s" if l[0] == "L" else "-c", l, 0, 0)
c = lambda k: f"{n(k)} " + ("цунь" if k == 1 else "цуня" if k != int(k) else "цуні" if k < 5 else "цунів")


def belly(code, h, side):
    a = f"Живіт, на {c(abs(h))} {'вище' if h > 0 else 'нижче'} пупка" if h else "Живіт, на рівні пупка"
    b = f"Abdomen, {abs(h)} cun {'above' if h > 0 else 'below'} the navel" if h else "Abdomen, level with the navel"
    p(
        code,
        "-b",
        a + (f", {c(side)} від середньої лінії." if side else ", на середній лінії."),
        b + (f", {side} cun from the midline." if side else ", on the midline."),
    )


for i, h in zip(range(19, 30), (6, 5, 4, 3, 2, 1, 0, -1, -2, -3, -4)):
    belly(f"ST{i}", h, 2)
for i, h in zip(range(11, 22), (-5, -4, -3, -2, -1, 0, 2, 3, 4, 5, 6)):
    belly(f"KI{i}", h, 0.5)
for i, h in zip((3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14), (-4, -3, -2, -1.5, -1, 1, 2, 3, 4, 5, 6)):
    belly(f"CV{i}", h, 0)


def rib(code, k, side):
    p(
        code,
        "-c",
        f"Груди, у {OL[k]} міжребер'ї" + (f", {c(side)} від середньої лінії." if side else ", на середній лінії."),
        f"Chest, in the {OE[k]} rib space" + (f", {side} cun from the midline." if side else ", on the midline."),
    )


for i, k in ((14, 1), (15, 2), (16, 3)):
    rib(f"ST{i}", k, 4)
for i, k in ((17, 5), (18, 4), (19, 3), (20, 2)):
    rib(f"SP{i}", k, 6)
for i, k in zip(range(22, 27), (5, 4, 3, 2, 1)):
    rib(f"KI{i}", k, 2)
for i, k in ((17, 4), (18, 3), (19, 2), (20, 1)):
    rib(f"CV{i}", k, 0)


def head(code, h, side, back=False):
    w = ("задньої", "back") if back else ("передньої", "front")
    p(
        code,
        "-h",
        f"Голова, на {c(h)} вище {w[0]} лінії волосся" + (f", {side[0]}." if side else ", на середній лінії."),
        f"Head, {h} cun above the {w[1]} hairline" + (f", {side[1]}." if side else ", on the midline."),
    )


S15 = ("1,5 цуня від середньої лінії", "1.5 cun from the midline")
PU = ("над зіницею", "above the pupil")
for i, h in zip(range(4, 9), (0.5, 1, 2.5, 4, 5.5)):
    head(f"BL{i}", h, S15)
for i, h in zip(range(15, 19), (0.5, 1.5, 2.5, 4)):
    head(f"GB{i}", h, PU)
head("GV18", 4, None, True)
head("GV19", 5.5, None, True)
for i, h in zip(range(20, 25), (5, 3.5, 2, 1, 0.5)):
    head(f"GV{i}", h, None)
# pinyin to Ukrainian by the usual (Palladius-like) table
INI = {
    "zh": "чж",
    "ch": "ч",
    "sh": "ш",
    "b": "б",
    "p": "п",
    "m": "м",
    "f": "ф",
    "d": "д",
    "t": "т",
    "n": "н",
    "l": "л",
    "g": "г",
    "k": "к",
    "h": "х",
    "j": "цз",
    "q": "ц",
    "x": "с",
    "r": "ж",
    "z": "цз",
    "c": "ц",
    "s": "с",
    "y": "",
    "w": "",
    "": "",
}
FIN = {
    "a": "а",
    "o": "о",
    "e": "е",
    "ai": "ай",
    "ei": "ей",
    "ao": "ао",
    "ou": "оу",
    "an": "ань",
    "en": "ень",
    "ang": "ан",
    "eng": "ен",
    "ong": "ун",
    "i": "і",
    "ia": "я",
    "ie": "є",
    "iao": "яо",
    "iu": "ю",
    "ian": "янь",
    "in": "інь",
    "iang": "ян",
    "ing": "ін",
    "iong": "юн",
    "u": "у",
    "ua": "уа",
    "uo": "о",
    "uai": "уай",
    "ui": "уй",
    "uan": "уань",
    "un": "унь",
    "uang": "уан",
    "ue": "юе",
    "v": "юй",
}
Y = {
    "ya": "я",
    "yan": "янь",
    "yang": "ян",
    "yao": "яо",
    "ye": "є",
    "yi": "ї",
    "yin": "їнь",
    "ying": "їн",
    "yong": "юн",
    "you": "ю",
    "yu": "юй",
    "yuan": "юань",
    "yue": "юе",
    "yun": "юнь",
    "wai": "вай",
    "wan": "вань",
    "wang": "ван",
    "wei": "вей",
    "wen": "вень",
    "wu": "у",
    "wo": "во",
    "er": "ер",
    "ju": "цзюй",
    "qu": "цюй",
    "xu": "сюй",
    "juan": "цзюань",
    "quan": "цюань",
    "xuan": "сюань",
    "jun": "цзюнь",
    "qun": "цюнь",
    "jue": "цзюе",
    "que": "цюе",
    "xue": "сюе",
    "lv": "люй",
    "zhi": "чжи",
    "chi": "чи",
    "shi": "ши",
    "ri": "жи",
    "zi": "цзи",
    "ci": "ци",
    "si": "си",
    "hui": "хуей",
    "guo": "го",
    "luo": "ло",
    "an": "ань",
    "e": "е",
    "ao": "ао",
}
SY = set(Y) | {i + f for i in INI for f in FIN if i and i not in "yw"}


def split(w):
    best = None

    def go(r, a):
        nonlocal best
        if not r:
            best = a if best is None or len(a) < len(best) else best
            return
        for k in range(min(6, len(r)), 0, -1):
            if r[:k] in SY:
                go(r[k:], a + [r[:k]])

    go(w, [])
    return best


def syl(s):
    if s in Y:
        return Y[s]
    i = next(i for i in ("zh", "ch", "sh") + tuple("bpmfdtnlgkhjqxrzcs") if s.startswith(i))
    return INI[i] + FIN[s[len(i) :]]


KNOWN = {"PC6": "Нейгуань", "HT7": "Шеньмень", "LI4": "Хегу", "GV20": "Байхуей", "BL1": "Цзінмін", "CV17": "Шаньчжун"}


def ukr(code, py):
    if code in KNOWN:
        return KNOWN[code]
    py = py.split(",")[0].strip().replace("'", "").replace(" ", "").lower()
    a = split(py)
    assert a, (code, py)
    return "".join(map(syl, a)).capitalize()


rows = []
C = json.load(open("codes.json"))
miss = [r[0] for r in C if r[0] not in P]
assert not miss and len(P) == 361, (miss, len(P))
for code, py, zh, _, _ in C:
    r, u, e = P[code]
    rows.append("\t".join([code, ukr(code, py), py.split(",")[0], zh, r, u, e]))
open("points.tsv", "w").write("\n".join(rows) + "\n")
