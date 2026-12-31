// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What's agreed between those that offer an interface and those that use it. */
public final class Contract extends Thing {
    /** The objects that use it. */
    public List<String> consumers() {
        return readList("consumers", String.class);
    }

    public Contract consumers(List<String> value) {
        put("consumers", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Contract created(Long value) {
        put("created", value);
        return this;
    }

    /** Markdown. */
    public String description() {
        return read("description", String.class);
    }

    public Contract description(String value) {
        put("description", value);
        return this;
    }

    /** The file it's read from again when somebody asks for that. Beside the project's file if it isn't a full path. */
    public String file() {
        return read("file", String.class);
    }

    public Contract file(String value) {
        put("file", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Contract id(String value) {
        put("id", value);
        return this;
    }

    public ContractKind kind() {
        return read("kind", ContractKind.class);
    }

    public Contract kind(ContractKind value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Contract name(String value) {
        put("name", value);
        return this;
    }

    /** The objects that offer it. */
    public List<String> providers() {
        return readList("providers", String.class);
    }

    public Contract providers(List<String> value) {
        put("providers", value);
        return this;
    }

    /** When that was read last, in milliseconds since 1970. */
    public Long read() {
        return read("read", Long.class);
    }

    public Contract read(Long value) {
        put("read", value);
        return this;
    }

    public List<Address> servers() {
        return readList("servers", Address.class);
    }

    public Contract servers(List<Address> value) {
        put("servers", value);
        return this;
    }

    /** The contract itself, as it was written or last read. */
    public String text() {
        return read("text", String.class);
    }

    public Contract text(String value) {
        put("text", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Contract updated(Long value) {
        put("updated", value);
        return this;
    }

    /** Where it can be looked at. It's only ever opened by a click. */
    public String url() {
        return read("url", String.class);
    }

    public Contract url(String value) {
        put("url", value);
        return this;
    }

    /** As people call it, such as 2.1. What the text says about itself can be another one. */
    public String version() {
        return read("version", String.class);
    }

    public Contract version(String value) {
        put("version", value);
        return this;
    }
}
