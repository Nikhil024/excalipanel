// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Lists replace the ones before, and labels are changed one by one. With another end it's led there on diagrams that show that, and taken off the others. */
public final class ConnectionFields extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public ConnectionFields description(String value) {
        put("description", value);
        return this;
    }

    public Direction direction() {
        return read("direction", Direction.class);
    }

    public ConnectionFields direction(Direction value) {
        put("direction", value);
        return this;
    }

    public String externalId() {
        return read("externalId", String.class);
    }

    public ConnectionFields externalId(String value) {
        put("externalId", value);
        return this;
    }

    public String from() {
        return read("from", String.class);
    }

    public ConnectionFields from(String value) {
        put("from", value);
        return this;
    }

    public List<String> handles() {
        return readList("handles", String.class);
    }

    public ConnectionFields handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public Map<String, String> labels() {
        return readMap("labels", String.class);
    }

    public ConnectionFields labels(Map<String, String> value) {
        put("labels", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public ConnectionFields links(List<Link> value) {
        put("links", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ConnectionFields name(String value) {
        put("name", value);
        return this;
    }

    public Relation relation() {
        return read("relation", Relation.class);
    }

    public ConnectionFields relation(Relation value) {
        put("relation", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public ConnectionFields status(Status value) {
        put("status", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public ConnectionFields tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public ConnectionFields technologies(List<String> value) {
        put("technologies", value);
        return this;
    }

    public String to() {
        return read("to", String.class);
    }

    public ConnectionFields to(String value) {
        put("to", value);
        return this;
    }

    public String via() {
        return read("via", String.class);
    }

    public ConnectionFields via(String value) {
        put("via", value);
        return this;
    }
}
