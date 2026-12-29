// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What organization-statistics.by-entity can be asked with. */
public final class OrganizationStatisticsByEntityQuery extends Thing {
    /** The first day, such as `2027-01-31`. Days are those of the server. */
    public String from() {
        return read("from", String.class);
    }

    public OrganizationStatisticsByEntityQuery from(String value) {
        put("from", value);
        return this;
    }

    /** This kind of record, such as `object` or `diagram`. */
    public String kind() {
        return read("kind", String.class);
    }

    public OrganizationStatisticsByEntityQuery kind(String value) {
        put("kind", value);
        return this;
    }

    /** This record. */
    public String record_() {
        return read("record", String.class);
    }

    public OrganizationStatisticsByEntityQuery record_(String value) {
        put("record", value);
        return this;
    }

    /** The last day, which is counted too. */
    public String to() {
        return read("to", String.class);
    }

    public OrganizationStatisticsByEntityQuery to(String value) {
        put("to", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public OrganizationStatisticsByEntityQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public OrganizationStatisticsByEntityQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
