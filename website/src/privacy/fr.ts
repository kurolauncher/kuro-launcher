import type { PrivacyText } from ".";

export const privacy: PrivacyText = {
  seoTitle: "Politique de confidentialité | Kuro Launcher",
  seoDescription:
    "Ce que Kuro Launcher et kurolauncher.xyz collectent, pourquoi, qui le reçoit et comment le désactiver : statistiques, Microsoft Clarity, partage de clips.",
  title: "Politique de confidentialité",
  updated: "Dernière mise à jour : 31 décembre 2026",
  markdown: `Kuro ne demande aucun compte. Votre bibliothèque, vos clips et vos réglages restent sur votre PC, sauf si vous choisissez de partager quelque chose. L'application envoie quelques statistiques d'utilisation seulement si vous l'acceptez, et ce site mesure ses visites.

Cette page concerne l'application Kuro et kurolauncher.xyz. Les deux sont gérés par l'équipe de Kuro Launcher, que vous pouvez joindre sur [Discord](https://discord.gg/mnvFkqQ7j).

## Les statistiques envoyées par l'application

Rien n'est envoyé tant que vous n'avez pas dit oui. Kuro pose la question une fois, au premier lancement ou après une mise à jour depuis une ancienne version. Avant la version 2.1, ces statistiques étaient envoyées sauf si vous les désactiviez.

Elles nous indiquent combien de personnes utilisent Kuro, quelles versions, et ce qu'il faut améliorer. Chaque envoi contient :

- un identifiant aléatoire créé pour votre installation, qui n'est lié ni à un nom, ni à un e-mail, ni à un compte de jeu
- la version de Kuro, votre système (Windows, macOS ou Linux) et votre canal de mise à jour
- le démarrage de Kuro, puis un signal par jour tant qu'il reste ouvert
- les jeux que vous lancez depuis Kuro, par leur titre, et le launcher d'où ils viennent
- le titre de chaque jeu que Kuro voit en cours, même si vous l'avez lancé ailleurs, et le nombre de minutes jouées. Les jeux que vous masquez de votre statut Discord ne sont pas envoyés.
- l'enregistrement d'un clip, s'il était automatique, et pour quel jeu. Le clip lui-même n'est jamais envoyé.

Notre serveur ajoute la date, l'heure et votre pays. Le pays est déduit de votre adresse IP, que nous n'enregistrons pas.

Quand vous ouvrez la fiche d'un jeu, Kuro demande aussi à notre serveur combien de temps il faut pour le terminer. Cela commence une fois que vous avez répondu à la question ci-dessus, même si vous avez refusé les statistiques. Cette demande contient le titre du jeu ou son numéro Steam, sans votre identifiant d'installation. Notre serveur obtient la réponse auprès d'IGDB, qui ne reçoit rien sur vous.

**Pour changer d'avis :** Paramètres → Avancé. « Partager des statistiques d'utilisation » active ou coupe les statistiques, et « Temps pour finir un jeu » a son propre interrupteur.

Les totaux affichés sur ce site, comme les joueurs actifs ou les parties lancées, viennent de ces statistiques. Ils ne montrent jamais un joueur en particulier.

## Ce qui reste sur votre PC

Votre bibliothèque, votre historique de jeu, vos clips, vos captures d'écran et vos réglages sont stockés sur votre ordinateur. Les commandes vocales utilisent la reconnaissance vocale de Windows hors ligne : votre voix ne nous est pas envoyée.

## Les services contactés par l'application

Pour fonctionner, Kuro se connecte directement à d'autres services. Comme tout site que vous visitez, ils voient votre adresse IP et appliquent leur propre politique de confidentialité.

- **Les boutiques et éditeurs de jeux**, comme Steam, Epic Games, Riot Games et Roblox, pour les visuels, les actualités, les prix, les succès et les statistiques. Si vous ajoutez une clé Steam, elle ne sert qu'avec Steam.
- **Riot Games, pour les clips VALORANT**, seulement si vous activez cette option. Elle est désactivée par défaut. Après une partie, Kuro utilise alors votre session Riot pour lire l'historique de la partie et corriger vos clips. Votre session n'est envoyée qu'à Riot, jamais à nous. Riot n'a pas approuvé cet usage : il peut y avoir un risque pour votre compte.
- **D'autres bases de données de jeux**, comme ProtonDB, SteamGridDB et CheapShark, pour la compatibilité, les visuels et les promotions.
- **GitHub**, pour télécharger Kuro et ses mises à jour.
- **Discord**, pour afficher sur votre profil le jeu auquel vous jouez. Vous pouvez le désactiver dans les paramètres de Kuro.

## Quand vous partagez un clip

Un clip ne quitte votre PC que si vous appuyez sur le bouton de partage ou d'envoi sur Discord.

- **Lien de partage :** le fichier est envoyé à Litterbox, qui le garde jusqu'à 72 heures. Si Litterbox ne répond pas, il est envoyé à Uguu, pour 3 heures environ. Toute personne qui a le lien peut voir le clip.
- **Streamable :** si vous avez ajouté votre compte Streamable, les clips y sont envoyés à la place et y restent jusqu'à ce que vous les supprimiez. Votre mot de passe est stocké sur votre PC, et chiffré sous Windows.
- **Discord :** le fichier est envoyé dans le salon que vous avez configuré.

## Ce site web

Nous utilisons **Microsoft Clarity** pour comprendre comment le site est utilisé et corriger ce qui ne marche pas. Clarity enregistre les pages vues, les clics, le défilement et les mouvements de la souris, le type d'appareil et de navigateur, et le pays. Nous pouvons ainsi revoir le déroulé d'une visite. Le site n'a aucun formulaire et ne demande jamais votre nom ni votre e-mail.

Microsoft indique que Clarity conserve les enregistrements 30 jours, et les cartes de chaleur et certains enregistrements jusqu'à 9 mois. Clarity utilise des cookies pour reconnaître un visiteur qui revient.

- **Dans l'Espace économique européen, au Royaume-Uni et en Suisse**, Clarity ne se charge que si vous l'acceptez. Votre pays est indiqué par Cloudflare, et nous ne l'enregistrons pas.
- **Dans les autres pays**, Clarity se charge avec la page.

Votre réponse est gardée six mois dans votre navigateur. Vous pouvez la changer à tout moment avec « Enregistrement des visites », en bas de chaque page : si vous refusez, Clarity s'arrête et ses cookies sont supprimés.

Si Global Privacy Control est activé dans votre navigateur, nous ne chargeons pas Clarity, sauf si vous l'acceptez vous-même. Le site fonctionne aussi bien sans. Voir aussi la [déclaration de confidentialité de Microsoft](https://www.microsoft.com/privacy/privacystatement).

Le site et notre serveur de statistiques sont hébergés par **Cloudflare**, qui traite les adresses IP pour afficher les pages et bloquer les attaques. Les téléchargements viennent de **GitHub**.

## Pourquoi nous utilisons ces données, et combien de temps

Les statistiques de l'application, et Clarity là où nous le demandons, reposent sur votre consentement, que vous pouvez retirer à tout moment. Pour le reste, nous nous appuyons sur notre intérêt légitime à comprendre comment Kuro et son site sont utilisés, et à les améliorer. Nous ne vendons pas ces données et n'affichons aucune publicité.

Nous supprimons chaque statistique d'utilisation au bout de 13 mois, et la fiche de votre installation 13 mois après votre dernière utilisation de Kuro. Nous ne gardons ensuite que des totaux généraux, comme le nombre de parties lancées. Vous pouvez demander la suppression des vôtres à tout moment.

Microsoft, Cloudflare et GitHub peuvent traiter des données hors de votre pays, notamment aux États-Unis.

## Vos droits

Selon votre pays, vous pouvez demander à consulter, corriger ou supprimer vos données, ou vous opposer à leur utilisation. Dans l'Union européenne, vous pouvez aussi saisir votre autorité de protection des données (en France, la CNIL).

Comme les statistiques ne portent aucun nom, il nous faut votre identifiant d'installation pour retrouver les vôtres. Sous Windows, c'est la valeur \`install_id\` dans ce fichier :

\`%APPDATA%\\com.personal.steamlauncher\\launcher_data.json\`

Envoyez-la à un membre de l'équipe en message privé sur [Discord](https://discord.gg/mnvFkqQ7j), pas dans un salon public. N'envoyez que cette valeur : le fichier contient aussi vos autres réglages.

## Modifications

Si ce que nous collectons change, nous mettrons à jour cette page et sa date. Le [code source de Kuro est public](https://github.com/Kurolauncher/kuro-launcher) : vous pouvez vérifier ce que l'application envoie.`,
};
