package io.github.eseifert.citeprocx;

import java.util.LinkedHashMap;
import java.util.Map;

/**
 * A person or an institution. Parts that are missing are empty.
 *
 * @param family the family name
 * @param given the given names
 * @param droppingParticle a particle that is left out if only the family name is shown, as in
 *     "Ludwig van Beethoven"
 * @param nonDroppingParticle a particle that always stands with the family name, as in "Willem de
 *     Kooning"
 * @param suffix a suffix such as "Jr."
 * @param literal the name of an institution, which has no other parts
 */
public record Name(
        String family,
        String given,
        String droppingParticle,
        String nonDroppingParticle,
        String suffix,
        String literal) {

    /**
     * Returns the name of a person.
     *
     * @param family the family name
     * @param given the given names
     * @return the name
     */
    public static Name of(String family, String given) {
        return new Name(family, given, "", "", "", "");
    }

    /**
     * Returns the name of an institution.
     *
     * @param name the name
     * @return the name
     */
    public static Name institution(String name) {
        return new Name("", "", "", "", "", name);
    }

    /**
     * Returns the same name with a particle such as "van", which is left out if only the family
     * name is shown.
     *
     * @param particle the particle
     * @return a new name
     */
    public Name withDroppingParticle(String particle) {
        return new Name(family, given, particle, nonDroppingParticle, suffix, literal);
    }

    /**
     * Returns the same name with a particle such as "de", which always stands with the family name.
     *
     * @param particle the particle
     * @return a new name
     */
    public Name withNonDroppingParticle(String particle) {
        return new Name(family, given, droppingParticle, particle, suffix, literal);
    }

    /**
     * Returns the same name with a suffix such as "Jr.".
     *
     * @param suffix the suffix
     * @return a new name
     */
    public Name withSuffix(String suffix) {
        return new Name(family, given, droppingParticle, nonDroppingParticle, suffix, literal);
    }

    Map<String, String> toMap() {
        Map<String, String> map = new LinkedHashMap<>();
        map.put("family", family);
        map.put("given", given);
        map.put("dropping-particle", droppingParticle);
        map.put("non-dropping-particle", nonDroppingParticle);
        map.put("suffix", suffix);
        map.put("literal", literal);
        map.values().removeIf(String::isEmpty);
        return map;
    }
}
