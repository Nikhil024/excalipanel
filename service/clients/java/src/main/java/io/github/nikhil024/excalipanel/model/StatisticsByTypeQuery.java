// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What statistics.by-type can be asked with. */
public final class StatisticsByTypeQuery extends Thing {
    /** The first day, such as `2027-01-31`. Days are those of the server. */
    public String from() {
        return read("from", String.class);
    }

    public StatisticsByTypeQuery from(String value) {
        put("from", value);
        return this;
    }

    /** The last day, which is counted too. */
    public String to() {
        return read("to", String.class);
    }

    public StatisticsByTypeQuery to(String value) {
        put("to", value);
        return this;
    }
}
